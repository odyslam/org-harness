use super::*;
use crate::SessionBinding;
use std::num::{NonZeroU32, NonZeroUsize};

pub(super) const BY_ACCOUNT: [&str; 2] = [
    "CREATE INDEX IF NOT EXISTS org_actions_account ON org_actions(scope,json_extract(record,'$.message.account'),id)",
    r#"CREATE INDEX IF NOT EXISTS org_actions_account ON org_actions(scope,(record::jsonb->'message'->>'account'),id COLLATE "C")"#,
];

const PAGE: [&str; 2] = [
    "SELECT CASE WHEN total <= CAST($1 AS INTEGER) THEN record END, CAST(total AS TEXT)
FROM (SELECT id, record, sum(length(CAST(record AS BLOB))) OVER (ORDER BY id) AS total
      FROM (SELECT id, record FROM org_actions
            WHERE scope = $2 AND id > $3 AND json_extract(record, '$.message.account') = $4
            ORDER BY id LIMIT $5))
ORDER BY id",
    r#"SELECT CASE WHEN total <= $1::text::numeric THEN record END, total::text
FROM (SELECT id, record, sum(octet_length(record)) OVER (ORDER BY id) AS total
      FROM (SELECT id COLLATE "C" AS id, record FROM org_actions
            WHERE scope = $2 AND id COLLATE "C" > $3 AND record::jsonb->'message'->>'account' = $4
            ORDER BY id LIMIT $5::text::bigint) AS candidates) AS sized
ORDER BY id"#,
];

#[derive(Clone, Debug, Serialize)]
struct ActionHint {
    id: ActionId,
    revision: u64,
    origin: SessionId,
    task: TaskId,
    destination: Destination,
    status: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct AccountActions {
    #[serde(skip)]
    scope: Scope,
    account: AccountId,
    entries: Vec<ActionHint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<ActionId>,
}

impl AccountActions {
    pub fn next(&self) -> Option<&ActionId> {
        self.next.as_ref()
    }

    pub(crate) fn authorize(&self, binding: &SessionBinding) -> Result<(), Error> {
        binding.authorize(&self.scope)?;
        if binding.context().read_account() != &self.account {
            return Err(Error::BindingConflict);
        }
        Ok(())
    }

    pub(crate) fn from_actions(
        binding: &SessionBinding,
        actions: Vec<Action>,
    ) -> Result<Self, Error> {
        if actions.windows(2).any(|pair| pair[0].id >= pair[1].id) {
            return Err(Error::InvalidRecord);
        }
        let account = binding.context().read_account().clone();
        let mut entries = Vec::new();
        for action in actions {
            if action.format != WriterSchema::MessageV1.format() || action.revision == 0 {
                return Err(Error::InvalidRecord);
            }
            binding.authorize(&action.scope)?;
            action.message.validate()?;
            if action.message.account == account {
                entries.push(ActionHint {
                    id: action.id,
                    revision: action.revision,
                    origin: action.origin,
                    task: action.task,
                    destination: action.message.destination,
                    status: action.state.label(),
                });
            }
        }
        Ok(Self {
            scope: binding.context().scope().clone(),
            account,
            entries,
            next: None,
        })
    }
}

impl ScopedActions {
    pub async fn account_page(
        &self,
        binding: &SessionBinding,
        after: Option<&ActionId>,
        limit: NonZeroU32,
        bytes: NonZeroUsize,
    ) -> Result<AccountActions, Error> {
        binding.authorize(&self.scope)?;
        let scope = serde_json::to_string(&self.scope)?;
        let account = binding.context().read_account();
        let count = (u64::from(limit.get()) + 1).to_string();
        let budget = bytes.to_string();
        let rows = self
            .store
            .sql
            .run(
                SqlAccess::Read,
                "actions.page",
                &[SqlStatement {
                    sql: self.store.sql.dialect().pick(&PAGE),
                    params: vec![
                        &budget,
                        &scope,
                        after.map_or("", ActionId::as_str),
                        account.as_str(),
                        &count,
                    ],
                }],
            )
            .await?;
        let rows = rows.first().ok_or(Error::InvalidRecord)?;
        let mut actions = Vec::new();
        for row in rows.iter().take(limit.get() as usize) {
            let [record, Some(size)] = row.as_slice() else {
                return Err(Error::InvalidRecord);
            };
            let Some(encoded) = record else {
                if actions.is_empty() {
                    return Err(Error::BudgetExceeded {
                        required: size.parse().map_err(|_| Error::InvalidRecord)?,
                        allowed: bytes.get(),
                    });
                }
                break;
            };
            let action = self.decode(encoded)?;
            if &action.message.account != account
                || after.is_some_and(|cursor| &action.id <= cursor)
            {
                return Err(Error::InvalidRecord);
            }
            actions.push(action);
        }
        let mut page = AccountActions::from_actions(binding, actions)?;
        if page.entries.len() < rows.len() {
            page.next = Some(page.entries.last().ok_or(Error::InvalidRecord)?.id.clone());
        }
        Ok(page)
    }
}
