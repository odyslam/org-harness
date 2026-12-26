use super::*;
use crate::{ActionId, actions::ActionState, catalog::CatalogStore};

impl ScopedTasks {
    async fn reply_catalog(&self, binding: &SessionBinding) -> Result<(), Error> {
        CatalogStore::open(
            self.sql.clone(),
            self.scope.clone(),
            binding.context().read_account().clone(),
            self.max_bytes,
        )
        .await?
        .check(binding)
        .await?;
        Ok(())
    }

    pub async fn watch_reply(
        &self,
        id: &TaskId,
        revision: u64,
        action: ActionId,
        verified_revision: u64,
        expires_at_ms: i64,
        now: i64,
    ) -> Result<Task, Error> {
        let mut task = self.read(id).await?;
        let TaskState::Reviewable { summary } = task.state() else {
            return Err(Error::RevisionConflict);
        };
        if revision != task.revision {
            return Err(Error::RevisionConflict);
        }
        if self.scope.principal().as_str().starts_with("space:") {
            return Err(Error::AccessDenied);
        }
        let binding = task.binding();
        self.reply_catalog(binding).await?;
        let event = self
            .finished_event(binding)
            .await?
            .ok_or(Error::RevisionConflict)?;
        let ResumeCause::ActionVerified {
            wait,
            verified_revision: verified,
        } = event.cause
        else {
            return Err(Error::RevisionConflict);
        };
        if wait.action != action || verified != verified_revision {
            return Err(Error::RequestConflict);
        }
        let sent = self
            .verified_action(binding, &wait)
            .await?
            .ok_or(Error::RequestConflict)?;
        let ActionState::Verified {
            dispatch, readback, ..
        } = sent.state
        else {
            return Err(Error::InvalidRecord);
        };
        if sent.revision != verified || readback.observed_at_ms > now {
            return Err(Error::RequestConflict);
        }

        task.state = TaskState::WaitingForReply {
            wait: ReplyWait {
                action,
                verified_revision,
                connection_revision: dispatch.review.connection_revision,
                parent_digest: reply::digest(&readback.provider_id)?,
                armed_at_ms: now,
                expires_at_ms,
            },
            summary: summary.clone(),
        };
        self.commit_transition(revision, task.advance()?, false)
            .await
    }

    pub async fn observe_reply(
        &self,
        route: &ReadbackRoute,
        observed: &ReplyObservation,
        now: i64,
    ) -> Result<(TaskEvent, bool), Error> {
        let mut task = self.read(&observed.task).await?;
        let binding = task.binding();
        if !route.matches(binding)
            || &observed.session != binding.session()
            || observed.account != route.account
            || observed.connection_revision != route.connection_revision
            || observed.received_at_ms > now
        {
            return Err(Error::AccessDenied);
        }
        self.reply_catalog(binding).await?;
        let revision = observed
            .revision
            .checked_add(1)
            .ok_or(Error::RevisionConflict)?;
        let wait = if task.revision == observed.revision {
            let TaskState::WaitingForReply { wait, .. } = task.state() else {
                return Err(Error::RevisionConflict);
            };
            if now >= wait.expires_at_ms {
                return Err(Error::RevisionConflict);
            }
            wait.clone()
        } else {
            let prior = self.event_at(binding, revision).await?;
            let ResumeCause::ReplyReceived { wait, .. } = prior.cause else {
                return Err(Error::RequestConflict);
            };
            wait
        };
        if observed.action != wait.action
            || observed.verified_revision != wait.verified_revision
            || route.connection_revision != wait.connection_revision
            || reply::digest(&observed.in_reply_to)? != wait.parent_digest
        {
            return Err(Error::RequestConflict);
        }
        let cause = ResumeCause::ReplyReceived {
            wait,
            reply_digest: reply::digest(&observed.provider_id)?,
            received_at_ms: observed.received_at_ms,
        };
        let mut duplicate = true;
        if task.revision == observed.revision {
            task.state = TaskState::Running {
                cause: cause.clone(),
            };
            match self
                .commit_transition(observed.revision, task.clone().advance()?, true)
                .await
            {
                Ok(_) => duplicate = false,
                Err(Error::RevisionConflict) => (),
                Err(e) => return Err(e),
            }
        }
        let event = self.event_at(task.binding(), revision).await?;
        if event.cause != cause {
            return Err(Error::RequestConflict);
        }
        Ok((event, duplicate))
    }
}
