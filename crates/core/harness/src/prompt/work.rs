use super::TurnContext;
use crate::{ArtifactId, Error, SessionBinding, TaskId};
use nanocode_durability_core::{Sql, SqlAccess, SqlRow, SqlStatement};
use serde::Serialize;
use std::num::{NonZeroU32, NonZeroU64};

const FILES: [&str; 2] = [
    "SELECT id,revision FROM org_artifact_heads WHERE scope=$1 AND account=$2 AND json_extract(record,'$.session')=$3 AND json_extract(record,'$.task')=$4 ORDER BY id LIMIT CAST($5 AS INTEGER)",
    "SELECT id,revision FROM org_artifact_heads WHERE scope=$1 AND account=$2 AND record::jsonb->>'session'=$3 AND record::jsonb->>'task'=$4 ORDER BY id LIMIT CAST($5 AS BIGINT)",
];
const TASKS: [&str; 2] = [
    "SELECT t.id,t.revision FROM org_task_origins o JOIN org_tasks t ON t.scope=o.scope AND t.id=o.id WHERE o.scope=$1 AND o.session=$2 AND json_extract(t.record,'$.binding.context.read_account')=$3 ORDER BY o.id LIMIT CAST($4 AS INTEGER)",
    "SELECT t.id,t.revision FROM org_task_origins o JOIN org_tasks t ON t.scope=o.scope AND t.id=o.id WHERE o.scope=$1 AND o.session=$2 AND t.record::jsonb#>>'{binding,context,read_account}'=$3 ORDER BY o.id LIMIT CAST($4 AS BIGINT)",
];

#[derive(Clone, Debug, Serialize)]
pub(super) struct SessionWork {
    #[serde(skip_serializing_if = "Option::is_none")]
    artifacts: Option<References<ArtifactId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tasks: Option<References<TaskId>>,
}

#[derive(Clone, Debug, Serialize)]
struct References<Id> {
    entries: Vec<Reference<Id>>,
    more: bool,
}

#[derive(Clone, Debug, Serialize)]
struct Reference<Id> {
    id: Id,
    revision: NonZeroU64,
}

fn references<Id: TryFrom<String, Error = Error> + Ord>(
    rows: &[SqlRow],
    limit: NonZeroU32,
) -> Result<Option<References<Id>>, Error> {
    if rows.is_empty() {
        return Ok(None);
    }
    let mut entries = Vec::new();
    for row in rows.iter().take(limit.get() as usize) {
        let [Some(id), Some(revision)] = row.as_slice() else {
            return Err(Error::InvalidRecord);
        };
        let id = Id::try_from(id.clone())?;
        if entries
            .last()
            .is_some_and(|last: &Reference<Id>| last.id >= id)
        {
            return Err(Error::InvalidRecord);
        }
        entries.push(Reference {
            id,
            revision: revision.parse().map_err(|_| Error::InvalidRecord)?,
        });
    }
    Ok(Some(References {
        more: rows.len() > entries.len(),
        entries,
    }))
}

impl SessionWork {
    pub(super) fn has_files(&self) -> bool {
        self.artifacts.is_some()
    }
}

impl TurnContext {
    pub async fn with_session_work(
        mut self,
        binding: &SessionBinding,
        sql: &dyn Sql,
        limit: NonZeroU32,
    ) -> Result<Self, Error> {
        self.authorize(binding)?;
        let scope = serde_json::to_string(&self.scope)?;
        let count = (u64::from(limit.get()) + 1).to_string();
        let account = self.read_account.as_str();
        let session = self.session.as_str();
        let rows = sql
            .run(
                SqlAccess::Read,
                "session.work",
                &[
                    SqlStatement {
                        sql: sql.dialect().pick(&FILES),
                        params: vec![&scope, account, session, self.task.as_str(), &count],
                    },
                    SqlStatement {
                        sql: sql.dialect().pick(&TASKS),
                        params: vec![&scope, session, account, &count],
                    },
                ],
            )
            .await?;
        let [artifacts, tasks] = rows.as_slice() else {
            return Err(Error::InvalidRecord);
        };
        let work = SessionWork {
            artifacts: references(artifacts, limit)?,
            tasks: references(tasks, limit)?,
        };
        self.session_work = (work.artifacts.is_some() || work.tasks.is_some()).then_some(work);
        Ok(self)
    }
}
