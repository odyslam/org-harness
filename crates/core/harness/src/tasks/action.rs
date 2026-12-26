use super::*;
use crate::{
    ActionId,
    actions::{Action, ActionState, ActionStore},
};

impl ScopedTasks {
    async fn bound_action(&self, binding: &SessionBinding, id: &ActionId) -> Result<Action, Error> {
        binding.authorize(&self.scope)?;
        let action = ActionStore::open(self.sql.clone())
            .await?
            .scoped(self.scope.clone())
            .read(id)
            .await?;
        if &action.origin != binding.session() || &action.task != binding.context().task() {
            return Err(Error::AccessDenied);
        }
        Ok(action)
    }

    pub async fn wait_for_action(
        &self,
        binding: &SessionBinding,
        expected: u64,
        action: ActionId,
        action_revision: u64,
        route: &ReadbackRoute,
        result_bytes: NonZeroUsize,
    ) -> Result<Task, Error> {
        let mut task = self.read(binding.context().task()).await?;
        task.authorize(binding)?;
        if task.revision != expected || !matches!(task.state, TaskState::Running { .. }) {
            return Err(Error::RevisionConflict);
        }
        let draft = self.bound_action(binding, &action).await?;
        if !route.matches(binding) || draft.message.account != route.account {
            return Err(Error::AccessDenied);
        }
        if draft.revision != action_revision {
            return Err(Error::RevisionConflict);
        }
        task.state = TaskState::WaitingForAction {
            wait: ActionWait {
                action,
                action_revision,
                connection_revision: Some(route.connection_revision.clone()),
                payload_digest: draft.copy_preview()?.payload_digest,
            },
        };
        let next = task.advance()?;
        let required = serde_json::to_vec(&next)?.len();
        if required > result_bytes.get() {
            return Err(Error::BudgetExceeded {
                required,
                allowed: result_bytes.get(),
            });
        }
        self.commit_transition(expected, next, false).await
    }

    pub async fn resume_verified_action(&self, observed: &Task) -> Result<(), Error> {
        let binding = observed.binding();
        binding.authorize(&self.scope)?;
        let mut task = self.read(binding.context().task()).await?;
        if &task != observed {
            return Err(Error::RevisionConflict);
        }
        let TaskState::WaitingForAction { wait } = task.state() else {
            return Ok(());
        };
        let action = self.bound_action(binding, &wait.action).await?;
        let ActionState::Verified { dispatch, .. } = &action.state else {
            return Ok(());
        };
        if &action.message.account != binding.context().read_account()
            || wait.connection_revision.as_ref() != Some(&dispatch.review.connection_revision)
            || dispatch.review.actor != *self.scope.principal()
            || dispatch.review.reviewed_revision != wait.action_revision
            || dispatch.review.payload_digest != wait.payload_digest
        {
            return Ok(());
        }
        let event = self
            .latest_event(binding)
            .await?
            .ok_or(Error::InvalidRecord)?;
        let attempts =
            TaskAttempts::open(self.sql.clone(), self.scope.clone(), self.max_bytes).await?;
        if !matches!(
            attempts.at(binding, event.revision).await?,
            Some(TaskAttempt {
                state: AttemptState::Finished { .. },
                ..
            })
        ) {
            return Ok(());
        }
        let catalog = crate::catalog::CatalogStore::open(
            self.sql.clone(),
            self.scope.clone(),
            action.message.account,
            self.max_bytes,
        )
        .await?;
        let current = catalog.read().await?;
        if current
            .as_ref()
            .map(|record| record.pin())
            .transpose()?
            .as_ref()
            != binding.context().catalog()
        {
            return Ok(());
        }

        task.state = TaskState::Running {
            cause: ResumeCause::ActionVerified {
                wait: wait.clone(),
                verified_revision: action.revision,
            },
        };
        self.commit_transition(task.revision(), task.advance()?, true)
            .await?;
        Ok(())
    }
}
