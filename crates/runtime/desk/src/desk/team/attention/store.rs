use super::*;
use nanocode_durability_core::{SqlAccess, SqlStatement};

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS org_attention (scope TEXT PRIMARY KEY, revision TEXT NOT NULL, record TEXT NOT NULL)";
const READ: &str = "SELECT record FROM org_attention WHERE scope=$1";
const WRITE: &str = "INSERT INTO org_attention(scope,revision,record) SELECT $1,$2,$3 WHERE $4='0' OR EXISTS (SELECT 1 FROM org_attention WHERE scope=$1 AND revision=$4) ON CONFLICT(scope) DO UPDATE SET revision=excluded.revision,record=excluded.record WHERE org_attention.revision=$4 RETURNING revision";

impl State {
    pub(super) async fn load(team: &Team, scope: &Scope) -> Result<Self> {
        let scope = serde_json::to_string(scope)?;
        team.sql
            .run(
                SqlAccess::Schema,
                "attention.schema",
                &[SqlStatement {
                    sql: SCHEMA,
                    params: vec![],
                }],
            )
            .await?;
        let rows = team
            .sql
            .run(
                SqlAccess::Read,
                "attention.read",
                &[SqlStatement {
                    sql: READ,
                    params: vec![&scope],
                }],
            )
            .await?;
        match rows.first().ok_or(Error::InvalidRecord)?.as_slice() {
            [] => Ok(Self::default()),
            [row] => {
                let encoded = row
                    .first()
                    .and_then(Option::as_deref)
                    .ok_or(Error::InvalidRecord)?;
                if encoded.len() > team.policy.workspace_bytes.get() {
                    return Err(Error::InvalidRecord.into());
                }
                Ok(serde_json::from_str(encoded)?)
            }
            _ => Err(Error::InvalidRecord.into()),
        }
    }

    pub(super) async fn save(&mut self, team: &Team, scope: &Scope) -> Result<()> {
        let key = serde_json::to_string(scope)?;
        let prior = self.revision.to_string();
        self.revision = self.revision.checked_add(1).ok_or(Error::InvalidRecord)?;
        let revision = self.revision.to_string();
        let record = serde_json::to_string(self)?;
        let allowed = team.policy.workspace_bytes.get();
        if record.len() > allowed {
            return Err(Error::BudgetExceeded {
                required: record.len(),
                allowed,
            }
            .into());
        }
        let rows = team
            .sql
            .transaction(
                "attention.write",
                &[SqlStatement {
                    sql: WRITE,
                    params: vec![&key, &revision, &record, &prior],
                }],
            )
            .await?;
        if rows
            .first()
            .and_then(|r| r.first())
            .and_then(|r| r.first())
            .and_then(Option::as_deref)
            != Some(&revision)
        {
            return Err(Error::RevisionConflict.into());
        }
        Ok(())
    }
}
