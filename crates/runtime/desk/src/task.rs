pub(crate) mod quota;
mod schedule;
pub(crate) use schedule::{admit, reservation, schedule};

use crate::{
    Result,
    desk::Policy,
    roles::{self, BoundRole},
};
use nanocode_agent::SessionLog;
use org_harness_runtime::{organization::OrganizationStore, tasks::*, *};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{num::NonZeroUsize, sync::Arc};

#[derive(Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    WatchReply {
        id: TaskId,
        revision: u64,
        action: ActionId,
        verified_revision: u64,
        expires_at_ms: i64,
    },
    Notify {
        id: TaskId,
        revision: u64,
        source: RequestId,
        event: RequestId,
    },
    Create {
        id: TaskId,
        role: RoleId,
        details: TaskDetails,
    },
    Delegate {
        id: TaskId,
        role: RoleId,
        details: TaskDetails,
    },
    List {},
    Read {
        id: TaskId,
    },
    Change {
        id: TaskId,
        revision: u64,
        change: TaskChange,
    },
    Tick {},
    Admit {
        id: TaskId,
    },
}

pub struct BindingFactory {
    pub scope: Scope,
    pub role: BoundRole,
}
impl TaskBindingFactory for BindingFactory {
    fn bind(&self, task: TaskId, session: SessionId) -> std::result::Result<SessionBinding, Error> {
        Ok(SessionBinding::new(
            session,
            ContextSnapshot::new(
                self.scope.clone(),
                task,
                AccountId::new("local-imports")?,
                self.role.revision.clone(),
                vec![],
                self.role.policy.clone(),
            )?,
        ))
    }
}

pub async fn apply(
    policy: &Policy,
    sql: Arc<dyn nanocode_durability_core::Sql + Send + Sync>,
    member: &PrincipalId,
    command: Command,
    now: i64,
) -> Result<Value> {
    let directory =
        OrganizationStore::open(sql.clone(), policy.scope.clone(), policy.workspace_bytes).await?;
    let access = directory.load().await?.access(member)?;
    let tasks =
        ScopedTasks::open(sql.clone(), access.scope().clone(), policy.workspace_bytes).await?;
    let delegate = matches!(&command, Command::Delegate { .. });
    let value = match command {
        Command::Create { id, role, details } | Command::Delegate { id, role, details } => {
            let intent = TaskDelegation {
                role: role.clone(),
                details: details.clone(),
            };
            if delegate && let Some(task) = tasks.delegated(&id, &intent).await? {
                let value = serde_json::to_value(task)?;
                budget(&value, policy.workspace_bytes)?;
                return Ok(value);
            }
            let role = roles::latest(&roles::open(sql.clone(), policy).await?, &role).await?;
            let scope = access.scope().clone();
            let catalog = catalog::CatalogStore::open(
                sql.clone(),
                scope.clone(),
                AccountId::new("local-imports")?,
                policy.workspace_bytes,
            )
            .await?;
            let session = SessionId::new(nanocode_platform::uuid_v7().to_string())?;
            let binding = if let Some(record) = catalog.read().await? {
                let memory = memory::MemoryStore::open(sql.clone())
                    .await?
                    .scoped(access.clone());
                let context = ContextSnapshot::new(
                    scope,
                    id,
                    AccountId::new("local-imports")?,
                    role.revision.clone(),
                    vec![],
                    role.policy.clone(),
                )?
                .with_preference_profile(
                    preferences::load(&memory, policy.request_bytes).await?,
                    policy.request_bytes,
                )?
                .with_catalog(&record, policy.request_bytes)?;
                SessionBinding::new(session, context)
            } else {
                BindingFactory { scope, role }.bind(id, session)?
            };
            serde_json::to_value(if delegate {
                tasks.delegate(binding, &intent, now).await?
            } else {
                tasks.create(binding, details).await?
            })?
        }
        Command::WatchReply {
            id,
            revision,
            action,
            verified_revision,
            expires_at_ms,
        } => serde_json::to_value(
            tasks
                .watch_reply(&id, revision, action, verified_revision, expires_at_ms, now)
                .await?,
        )?,
        Command::Notify {
            id,
            revision,
            source,
            event,
        } => {
            let task = tasks.read(&id).await?;
            let binding = task.binding();
            let next = revision.checked_add(1).ok_or(Error::RevisionConflict)?;
            let repeated = if task.revision() == revision {
                match tasks
                    .change(
                        binding,
                        revision,
                        TaskChange::Notify {
                            source: source.clone(),
                            event: event.clone(),
                        },
                        now,
                    )
                    .await
                {
                    Ok(_) => false,
                    Err(Error::RevisionConflict) => true,
                    Err(error) => return Err(error.into()),
                }
            } else {
                true
            };
            let (recorded, acknowledged) = tasks.event_delivery(binding, next).await?;
            if recorded.cause != (ResumeCause::ExternalEvent { source, event }) {
                return Err(Error::RequestConflict.into());
            }
            let (request, _) = task_event_turn(access.scope(), &recorded)?;
            let attempts =
                TaskAttempts::open(sql, access.scope().clone(), policy.workspace_bytes).await?;
            let latest = attempts.at(binding, next).await?;
            let current = tasks.read(&id).await?;
            current.authorize(binding)?;
            let status = match latest {
                Some(attempt) => match attempt.state {
                    AttemptState::Reserved { .. } => "reserved",
                    AttemptState::Finished { .. } => "finished",
                    AttemptState::Failed { .. } => "failed",
                },
                _ if current.revision() != next => "superseded",
                _ => "persisted",
            };
            if directory.load().await?.access(member)?.scope() != access.scope() {
                return Err(Error::AccessDenied.into());
            }
            json!({"request":request,"revision":next,"duplicate":repeated,"outbox_acknowledged":acknowledged,"worker":status})
        }
        Command::List {} => serde_json::to_value(tasks.list().await?)?,
        Command::Read { id } => serde_json::to_value(tasks.read(&id).await?)?,
        Command::Change {
            id,
            revision,
            change,
        } => {
            let current = tasks.read(&id).await?;
            serde_json::to_value(
                tasks
                    .change(current.binding(), revision, change, now)
                    .await?,
            )?
        }
        Command::Admit { id } => {
            let current = tasks.read(&id).await?;
            let log = prepare(sql, &tasks, current.binding(), policy.request_bytes).await?;
            reports(&log).await?
        }
        Command::Tick {} => {
            let mut report = vec![];
            advance_due(&tasks, now).await?;
            for task in tasks.list().await? {
                let log =
                    prepare(sql.clone(), &tasks, task.binding(), policy.request_bytes).await?;
                report.push(json!({"task":task,"inbox":reports(&log).await?}));
            }
            serde_json::to_value(report)?
        }
    };
    budget(&value, policy.workspace_bytes)?;
    Ok(value)
}

pub fn next_runnable<'a>(tasks: &'a [Task], previous: &[TaskAttempt]) -> Option<&'a Task> {
    tasks.iter().find(|task| {
        matches!(task.state(), TaskState::Running { .. })
            && !previous.iter().any(|attempt| {
                &attempt.task == task.binding().context().task()
                    && attempt.revision >= task.revision()
            })
    })
}

pub async fn advance_due(tasks: &ScopedTasks, now: i64) -> Result<()> {
    Ok(advance_due_tasks(tasks, now).await?)
}

pub async fn prepare(
    sql: Arc<dyn nanocode_durability_core::Sql + Send + Sync>,
    tasks: &ScopedTasks,
    binding: &SessionBinding,
    max_bytes: NonZeroUsize,
) -> Result<Arc<SessionLog<dyn nanocode_durability_core::Sql + Send + Sync>>> {
    Ok(prepare_task_inbox(sql, tasks, binding, max_bytes).await?)
}
async fn reports<H: nanocode_durability_core::Sql + Send + Sync + ?Sized + 'static>(
    log: &SessionLog<H>,
) -> Result<Value> {
    let rows = log
        .pending()
        .await?
        .into_iter()
        .map(|record| record.report())
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(serde_json::to_value(rows)?)
}
fn budget(value: &impl Serialize, max_bytes: NonZeroUsize) -> Result<()> {
    let required = serde_json::to_vec(value)?.len();
    if required > max_bytes.get() {
        return Err(Error::BudgetExceeded {
            required,
            allowed: max_bytes.get(),
        }
        .into());
    }
    Ok(())
}
