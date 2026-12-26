//! Shared spaces in the desk: members create a space, add colleagues and chat in
//! it. Messages are people talking to each other; posting one runs no model.
//! A message that mentions `@agent` asks the space's agent, which a host with a
//! model answers in the space's own session; its reply rides on that message.
//! The organization's existing space rules decide every operation.
mod learning;
use super::Policy;
use crate::Result;
pub use learning::learning;
use nanocode_durability_core::Sql;
use org_harness_runtime::{
    AccountId, Error, PrincipalId, RequestId, Scope, SessionRegistry, SpaceId,
    conversation::{ConversationLog, TurnState},
    organization::{Membership, Organization, OrganizationStore, SpaceRole, SpaceState},
    spaces::SpaceMessages,
};
use serde_json::{Value, json};
use std::sync::Arc;

/// The spaces a member belongs to, with their people, for the snapshot.
pub fn list(org: &Organization, principal: &PrincipalId) -> Value {
    let spaces: Vec<_> = org
        .member_spaces(principal)
        .into_iter()
        .filter_map(|(scope, space)| {
            let (id, _) = org.space_of(&scope)?;
            let can_manage = &space.owner == principal || &org.owner == principal;
            // Whoever manages an open space picks colleagues from the active
            // members who are not in it yet, instead of guessing their IDs.
            let candidates: Vec<_> = if can_manage && space.state == SpaceState::Open {
                org.members
                    .iter()
                    .filter(|(who, membership)| {
                        matches!(membership, Membership::Active { .. })
                            && !space.members.contains_key(*who)
                    })
                    .map(|(who, _)| who)
                    .collect()
            } else {
                Vec::new()
            };
            Some(json!({
                "id": id,
                "name": space.name,
                "goal": space.goal,
                "state": space.state,
                "owner": space.owner,
                "role": space.members.get(principal),
                "revision":org.revision,
                "can_manage": can_manage,
                "candidates": candidates,
                "members": space.members.iter().map(|(principal, role)| json!({"principal":principal,"role":role})).collect::<Vec<_>>(),
            }))
        })
        .collect();
    json!(spaces)
}

/// A readable ID from the space's name, with a random suffix so two spaces with
/// the same name never collide.
fn new_id(name: &str) -> Result<SpaceId> {
    let mut slug = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() >= 24 {
            break;
        }
    }
    let slug = slug.trim_end_matches('-');
    let suffix = &nanocode_platform::uuid_v4().simple().to_string()[..6];
    Ok(SpaceId::new(if slug.is_empty() {
        format!("space-{suffix}")
    } else {
        format!("{slug}-{suffix}")
    })?)
}

pub async fn create(
    directory: &OrganizationStore,
    mut org: Organization,
    principal: &PrincipalId,
    name: String,
    goal: String,
) -> Result<Value> {
    let id = new_id(&name)?;
    let account = AccountId::new(format!("space-{}", id.as_str()))?;
    org.create_space(
        principal,
        id.clone(),
        name.trim().into(),
        goal.trim().into(),
        account,
    )?;
    let saved = directory.save(&org).await?;
    Ok(json!({"id":id,"revision":saved.revision}))
}

pub async fn member(
    directory: &OrganizationStore,
    mut org: Organization,
    principal: &PrincipalId,
    space: SpaceId,
    target: PrincipalId,
    role: Option<SpaceRole>,
) -> Result<Value> {
    let who = target.as_str().to_owned();
    org.set_space_member(principal, &space, target, role)
        .map_err(|error| match error {
            // The only input the rules refuse here is someone who is not an
            // active member, and only a manager of the space gets this far.
            Error::InvalidInput(_) => Error::InvalidInput(format!(
                "{who} is not an active member of this organization. Pick someone from the list, or ask the organization owner to add them to the team first."
            )),
            error => refused(error),
        })?;
    let saved = directory.save(&org).await?;
    Ok(json!({"ok":true,"revision":saved.revision}))
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryCursor {
    space: SpaceId,
    revision: u64,
    last: org_harness_runtime::SessionId,
}

pub async fn history(
    sql: Arc<dyn Sql + Send + Sync>,
    policy: &Policy,
    directory: &OrganizationStore,
    principal: &PrincipalId,
    space: SpaceId,
    after: Option<HistoryCursor>,
    limit: Option<std::num::NonZeroU32>,
) -> Result<Value> {
    use org_harness_runtime::RecallPage;
    let org = directory.load().await?;
    let scope = Scope::space(org.organization.clone(), &space);
    org.space_member(&scope, principal).map_err(refused)?;
    let limit = limit.unwrap_or(policy.memory_page_items);
    if limit > policy.memory_page_items {
        return Err(Error::InvalidInput("history page exceeds host limit".into()).into());
    }
    if after
        .as_ref()
        .is_some_and(|c| c.revision != org.revision || c.space != space)
    {
        return Err(Error::RevisionConflict.into());
    }
    let registry = SessionRegistry::open(sql).await?;
    let page = registry
        .space_foreground_page(
            &org,
            principal,
            &space,
            after.as_ref().map(|c| &c.last),
            limit,
            policy.workspace_bytes,
        )
        .await?;
    let reply = match page {
        RecallPage::Indexing => json!({"sessions":[],"incomplete":"indexing"}),
        RecallPage::Ready { sessions, more } => {
            let next = if more {
                Some(HistoryCursor {
                    space,
                    revision: org.revision,
                    last: sessions.last().ok_or(Error::InvalidRecord)?.clone(),
                })
            } else {
                None
            };
            json!({"sessions":sessions,"next":next})
        }
    };
    let current = directory.load().await?;
    current.space_member(&scope, principal).map_err(refused)?;
    if current.revision != org.revision {
        return Err(Error::RevisionConflict.into());
    }
    bounded(&reply, policy)?;
    Ok(reply)
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WriterGrant {
    organization: org_harness_runtime::OrganizationId,
    space: SpaceId,
    account: AccountId,
    connection_revision: org_harness_runtime::Revision,
    expires_at_ms: i64,
    send_enabled: bool,
}

fn writer_authority(
    writers: Option<&str>,
    scope: &Scope,
    space: &SpaceId,
    account: &AccountId,
    now: i64,
) -> Result<org_harness_runtime::actions::AccountAuthority> {
    let unavailable = || {
        Error::InvalidInput("A current writer grant for this space and account is required".into())
    };
    let grants: Vec<WriterGrant> =
        serde_json::from_str(writers.ok_or_else(unavailable)?).map_err(|_| unavailable())?;
    let mut matching = grants
        .into_iter()
        .filter(|g| &g.organization == scope.organization() && &g.space == space);
    let grant = matching.next().ok_or_else(unavailable)?;
    if matching.next().is_some()
        || &grant.account != account
        || !grant.send_enabled
        || grant.expires_at_ms <= now
    {
        return Err(unavailable().into());
    }
    Ok(org_harness_runtime::actions::AccountAuthority {
        scope: scope.clone(),
        account: grant.account,
        connection_revision: grant.connection_revision,
        expires_at_ms: grant.expires_at_ms,
        send_enabled: grant.send_enabled,
    })
}

pub async fn writer(
    sql: Arc<dyn Sql + Send + Sync>,
    policy: &Policy,
    directory: &OrganizationStore,
    principal: &PrincipalId,
    space: SpaceId,
    command: super::backend::SpaceWriter,
    writers: Option<&str>,
) -> Result<Value> {
    use super::backend::SpaceWriter;
    use org_harness_runtime::{
        SessionId, TaskId,
        actions::{ActionStore, MessageDraft},
        spaces::SpaceMember,
    };
    let listing = matches!(command, SpaceWriter::List {});
    let actions = ActionStore::open(sql).await?;
    let org = directory.load().await?;
    let scope = Scope::space(org.organization.clone(), &space);
    let authorize = |org: &Organization| -> Result<()> {
        if listing {
            if org.space_member(&scope, principal).map_err(refused)? != SpaceRole::Contributor {
                return Err(refused(Error::AccessDenied).into());
            }
        } else {
            org.space_contributor(&scope, principal).map_err(refused)?;
        }
        Ok(())
    };
    authorize(&org)?;
    let account = &org.space_of(&scope).ok_or(Error::InvalidRecord)?.1.account;
    let actions = actions.scoped(scope.clone());
    let message = |destination, body| MessageDraft {
        account: account.clone(),
        destination,
        body,
    };
    let now = super::now()?;
    let grant = || writer_authority(writers, &scope, &space, account, now);
    let value = match command {
        SpaceWriter::List {} => {
            let drafts = actions.list(policy.workspace_bytes).await?;
            if drafts.iter().any(|a| &a.message.account != account) {
                return Err(Error::BindingConflict.into());
            }
            json!({"actions":drafts})
        }
        SpaceWriter::Draft {
            id,
            destination,
            body,
        } => {
            let task = TaskId::new(id.as_str())?;
            let action = actions
                .prepare(
                    id,
                    SessionId::new("space-review")?,
                    task,
                    message(destination, body),
                )
                .await?;
            json!({"id":action.id,"revision":action.revision})
        }
        SpaceWriter::Revise {
            id,
            revision,
            destination,
            body,
        } => {
            if &actions.read(&id).await?.message.account != account {
                return Err(Error::BindingConflict.into());
            }
            let action = actions
                .revise(&id, revision, message(destination, body))
                .await?;
            json!({"id":action.id,"revision":action.revision})
        }
        SpaceWriter::Preview { id, revision } => {
            let authority = grant()?;
            let preview = actions
                .writer_preview(&id, revision, &authority, now)
                .await
                .map_err(refused)?;
            json!({"preview":preview,"grant_expires_at_ms":authority.expires_at_ms})
        }
        SpaceWriter::Approve {
            preview,
            expires_at_ms,
        } => {
            let authority = grant()?;
            let current = actions
                .writer_preview(&preview.id, preview.revision, &authority, now)
                .await
                .map_err(refused)?;
            if current != *preview {
                return Err(Error::RevisionConflict.into());
            }
            let member = SpaceMember::new(directory.clone(), scope.clone(), principal.clone());
            let action = member
                .approve_draft(
                    &actions,
                    &preview.id,
                    preview.revision,
                    &authority,
                    super::now()?,
                    expires_at_ms,
                )
                .await
                .map_err(refused)?;
            json!({"id":action.id,"revision":action.revision,"approved_by":principal,"dispatched":false})
        }
        SpaceWriter::Dismiss {
            id,
            revision,
            reason,
        } => {
            if &actions.read(&id).await?.message.account != account {
                return Err(Error::BindingConflict.into());
            }
            let action = actions.dismiss(&id, revision, reason).await?;
            json!({"id":action.id,"revision":action.revision})
        }
    };
    let current = directory.load().await?;
    authorize(&current)?;
    if &current
        .space_of(&scope)
        .ok_or(Error::InvalidRecord)?
        .1
        .account
        != account
    {
        return Err(Error::BindingConflict.into());
    }
    bounded(&value, policy)?;
    Ok(value)
}

pub struct TaskDecision {
    pub space: SpaceId,
    pub id: org_harness_runtime::TaskId,
    pub revision: u64,
    pub change: org_harness_runtime::tasks::TaskChange,
}

impl TaskDecision {
    pub async fn apply(
        self,
        sql: Arc<dyn Sql + Send + Sync>,
        policy: &Policy,
        directory: &OrganizationStore,
        principal: &PrincipalId,
    ) -> Result<Value> {
        use org_harness_runtime::{
            spaces::SpaceMember,
            tasks::{ScopedTasks, TaskChange},
        };
        let org = directory.load().await?;
        let scope = Scope::space(org.organization.clone(), &self.space);
        org.space_contributor(&scope, principal).map_err(refused)?;
        if !matches!(
            self.change,
            TaskChange::Answer { .. }
                | TaskChange::Accept {}
                | TaskChange::Edit { .. }
                | TaskChange::Cancel { .. }
        ) {
            return Err(Error::InvalidInput(
                "space controls allow edits, answers, acceptance or cancellation only".into(),
            )
            .into());
        }
        let tasks = ScopedTasks::open(sql, scope.clone(), policy.workspace_bytes).await?;
        let current = tasks.read(&self.id).await.map_err(refused)?;
        let binding = current.binding();
        if &org.space_of(&scope).ok_or(Error::InvalidRecord)?.1.account
            != binding.context().read_account()
        {
            return Err(Error::BindingConflict.into());
        }
        let member = SpaceMember::new(directory.clone(), scope.clone(), principal.clone());
        let now = super::now()?;
        let preview = current.preview_by(
            self.revision,
            self.change.clone(),
            Some(principal.clone()),
            now,
        )?;
        let reply = json!({"task":preview.summary(),"worker_admitted":false});
        bounded(&reply, policy)?;
        let saved = member
            .change_task(&tasks, binding, self.revision, self.change, now)
            .await
            .map_err(refused)?;
        if saved != preview {
            return Err(Error::InvalidRecord.into());
        }
        directory
            .load()
            .await?
            .space_member(&scope, principal)
            .map_err(refused)?;
        Ok(reply)
    }
}

pub async fn artifact(
    sql: Arc<dyn Sql + Send + Sync>,
    policy: &Policy,
    directory: &OrganizationStore,
    principal: &PrincipalId,
    space: &SpaceId,
    command: super::backend::SpaceArtifact,
) -> Result<Value> {
    use super::backend::SpaceArtifact;
    use org_harness_runtime::{
        ContextSnapshot, Revision, SessionBinding, SessionId, TaskId, artifacts::ScopedArtifacts,
    };
    let org = directory.load().await?;
    let scope = Scope::space(org.organization.clone(), space);
    org.space_member(&scope, principal).map_err(refused)?;
    let account = org
        .space_of(&scope)
        .ok_or(Error::InvalidRecord)?
        .1
        .account
        .clone();
    let store = ScopedArtifacts::open(
        sql,
        scope.clone(),
        account.clone(),
        policy.workspace_bytes.min(policy.request_bytes),
    )
    .await?;
    let value = match command {
        SpaceArtifact::List { after } => serde_json::to_value(
            store
                .list(
                    after.as_ref(),
                    policy.memory_page_items,
                    policy.request_bytes,
                )
                .await?,
        )?,
        SpaceArtifact::Read { id, revision } => {
            let (artifact, contributor) = store.read_revision(&id, revision).await?;
            json!({"artifact":artifact,"contributor":contributor})
        }
        SpaceArtifact::Write { write } => {
            org.space_contributor(&scope, principal).map_err(refused)?;
            let task = if write.expected.is_some() {
                store.read(&write.id, None).await?.info.task
            } else {
                TaskId::new(write.id.as_str())?
            };
            let binding = SessionBinding::new(
                SessionId::new("space-review")?,
                ContextSnapshot::new(
                    scope.clone(),
                    task,
                    account,
                    Revision::new("artifact-review-v1")?,
                    vec![],
                    "Space contributor document edit without model execution".into(),
                )?,
            );
            let current = directory.load().await?;
            let info = store
                .write_in_space(&current, principal, &binding, *write, super::now()?)
                .await
                .map_err(refused)?;
            json!({"info":info,"contributor":principal})
        }
    };
    directory
        .load()
        .await?
        .space_member(&scope, principal)
        .map_err(refused)?;
    bounded(&value, policy)?;
    Ok(value)
}

fn bounded(value: &Value, policy: &Policy) -> Result<()> {
    let required = serde_json::to_vec(value)?.len();
    if required > policy.request_bytes.get() {
        return Err(Error::BudgetExceeded {
            required,
            allowed: policy.request_bytes.get(),
        }
        .into());
    }
    Ok(())
}

pub async fn messages(
    sql: Arc<dyn Sql + Send + Sync>,
    policy: &Policy,
    org: &Organization,
    principal: &PrincipalId,
    space: &SpaceId,
    after: Option<u64>,
) -> Result<Value> {
    let scope = Scope::space(org.organization.clone(), space);
    let page = SpaceMessages::open(sql.clone())
        .await?
        .page(
            org,
            &scope,
            principal,
            after.unwrap_or(0),
            policy.memory_page_items,
            policy.request_bytes,
        )
        .await
        .map_err(refused)?;
    let account = &org.space_of(&scope).ok_or(Error::InvalidRecord)?.1.account;
    let replies = replies(sql, policy, &scope, account).await?;
    let mut value = serde_json::to_value(&page)?;
    for (message, item) in page.messages.iter().zip(
        value["messages"]
            .as_array_mut()
            .ok_or(Error::InvalidRecord)?,
    ) {
        if message.mention {
            let reply = replies.get(&message.request);
            if let Some((session, _)) = reply {
                item["reply_session"] = json!(session);
            }
            item["reply"] = match reply.map(|(_, state)| state) {
                Some(TurnState::Running { stage, partial, .. }) => {
                    json!({"status":"running","stage":stage,"partial":partial})
                }
                Some(state) => serde_json::to_value(state)?,
                // No host with a model took the mention: none is connected,
                // the agent was busy, or the host runs no agent in spaces.
                None => json!({"status":"unavailable"}),
            };
        }
    }
    bounded(&value, policy)?;
    Ok(value)
}

/// The agent's turns in a space's sessions, by the request of the message that
/// asked for each.
async fn replies(
    sql: Arc<dyn Sql + Send + Sync>,
    policy: &Policy,
    scope: &Scope,
    account: &AccountId,
) -> Result<std::collections::BTreeMap<RequestId, (org_harness_runtime::SessionId, TurnState)>> {
    let registry = SessionRegistry::open(sql.clone()).await?;
    let mut replies = std::collections::BTreeMap::new();
    for session in registry.sessions(scope, policy.workspace_bytes).await? {
        let binding = registry.load(scope, &session).await?;
        if binding.context().read_account() != account
            || registry.start_state(scope, &session).await?.is_none()
        {
            continue;
        }
        let log = ConversationLog::open(sql.clone(), binding, policy.workspace_bytes).await?;
        for turn in log.load().await?.turns {
            if replies
                .insert(turn.request, (session.clone(), turn.state))
                .is_some()
            {
                return Err(Error::InvalidRecord.into());
            }
        }
    }
    Ok(replies)
}

#[allow(clippy::too_many_arguments)]
pub async fn send(
    sql: Arc<dyn Sql + Send + Sync>,
    policy: &Policy,
    org: &Organization,
    principal: &PrincipalId,
    space: &SpaceId,
    request: RequestId,
    text: String,
    after: Option<u64>,
) -> Result<Value> {
    let message = SpaceMessages::open(sql)
        .await?
        .post(
            org,
            &Scope::space(org.organization.clone(), space),
            request,
            principal.clone(),
            text,
            after,
            super::now()?,
            policy.request_bytes,
        )
        .await
        .map_err(refused)?;
    Ok(serde_json::to_value(message)?)
}

/// A refusal inside a space is not lost sign-in: hosts answer `AccessDenied`
/// as expired access. It also does not say whether the space exists.
pub(super) fn refused(error: Error) -> Error {
    match error {
        Error::AccessDenied | Error::NotFound => {
            Error::InvalidInput("no such space, or you cannot do that in it; ask its owner".into())
        }
        error => error,
    }
}
