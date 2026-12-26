mod context;
pub mod recent;
use super::*;
use org_harness_runtime::{
    catalog::{CatalogPin, CatalogRecord},
    evidence::{
        CompactRecord,
        github::{Source, Sweep},
    },
    tasks::TaskDetails,
};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

pub use super::source::Host;
use super::source::{self, digest};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    interval_ms: NonZeroU32,
    attempts: NonZeroU32,
    timeout_ms: NonZeroU32,
    pages: NonZeroU32,
    page_items: NonZeroU32,
    request_bytes: NonZeroU32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    recent_sessions: Vec<SessionId>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Control {
    Read,
    Enable {
        revision: u64,
        pin: CatalogPin,
        policy: Policy,
    },
    Pause {
        revision: u64,
    },
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Control {
        control: Control,
    },
    Poll,
    Check {
        attempt: SessionId,
        target: Option<recent::Target>,
    },
    Page {
        attempt: SessionId,
        sweep: Sweep,
        status: u16,
        body: String,
    },
    Dispatch {
        attempt: SessionId,
        bytes: NonZeroU32,
        #[serde(default)]
        recent: Vec<recent::Receipt>,
    },
    Finish {
        attempt: SessionId,
        report: Value,
    },
    Fail {
        attempt: SessionId,
    },
}

#[derive(Serialize, Deserialize)]
struct Grant {
    pin: CatalogPin,
    route: String,
    epoch: u64,
    remaining: u32,
    policy: Policy,
}

#[derive(Serialize, Deserialize, Default)]
enum Phase {
    #[default]
    Paused,
    Waiting {
        grant: Grant,
        due: i64,
    },
    Running {
        grant: Grant,
        attempt: SessionId,
        deadline: i64,
        stage: Stage,
    },
    Incomplete,
    Exhausted,
}

#[derive(Serialize, Deserialize)]
enum Stage {
    Reading { digest: String },
    Ready(Pending),
    Sent(Pending),
}

#[derive(Serialize, Deserialize)]
struct Pending {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    targets: Vec<recent::Target>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    recent: Vec<recent::Receipt>,
    context: String,
    candidates: BTreeMap<String, Candidate>,
}

#[derive(Serialize, Deserialize)]
struct Candidate {
    task: TaskId,
    url: String,
    updated: String,
    fingerprint: String,
}

#[derive(Serialize, Deserialize)]
struct Checkpoint {
    at_ms: i64,
    pages: usize,
    records: usize,
    digest: String,
}

#[derive(Serialize, Deserialize)]
struct Deferred {
    fingerprint: String,
    task: TaskId,
    revision: u64,
}

#[derive(Serialize, Deserialize, Default)]
struct State {
    revision: u64,
    phase: Phase,
    attempts: u64,
    requests: u64,
    route: Option<String>,
    coverage: Option<Checkpoint>,
    reviewed: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    deferred: BTreeMap<String, Deferred>,
    last: Option<Value>,
    handoff: Option<Value>,
}

impl State {
    fn occurrence(&self) -> Option<Value> {
        let Phase::Running { attempt, stage, .. } = &self.phase else {
            return None;
        };
        let stage = match stage {
            Stage::Reading { .. } => "reading",
            Stage::Ready(_) => "ready",
            Stage::Sent(_) => "request_reserved",
        };
        Some(json!({"attempt":attempt,"number":self.attempts,"stage":stage}))
    }

    fn status(&self) -> Value {
        let (status, alarm, grant) = match &self.phase {
            Phase::Paused => ("paused", None, None),
            Phase::Incomplete => ("incomplete", None, None),
            Phase::Exhausted => ("exhausted", None, None),
            Phase::Waiting { due, grant } => ("scheduled", Some(*due), Some(grant)),
            Phase::Running {
                deadline, grant, ..
            } => ("running", Some(*deadline), Some(grant)),
        };
        json!({
            "status":status, "revision":self.revision, "alarm_ms":alarm, "grant":grant,
            "attempts":self.attempts, "requests":self.requests, "current":self.occurrence(),
            "coverage":self.coverage, "last":self.last, "handoff":self.handoff
        })
    }

    fn stop(&mut self, now: i64, reason: &str) {
        self.last = Some(json!({"at_ms":now,"outcome":"incomplete","reason":reason}));
        self.phase = Phase::Incomplete;
    }

    fn complete(
        &mut self,
        grant: Grant,
        now: i64,
        outcome: &str,
        task: Option<&TaskId>,
    ) -> Result<()> {
        self.last = Some(json!({"at_ms":now,"outcome":outcome,"task":task}));
        self.phase = if grant.remaining == 0 {
            Phase::Exhausted
        } else {
            Phase::Waiting {
                due: now
                    .checked_add(i64::from(grant.policy.interval_ms.get()))
                    .ok_or(Error::InvalidRecord)?,
                grant,
            }
        };
        Ok(())
    }
}

struct Authority<'a> {
    source: &'a Source,
    record: CatalogRecord,
    timeout_ms: NonZeroU32,
    epoch: u64,
    route: String,
}

impl Authority<'_> {
    fn check(&self, grant: &Grant) -> Result<()> {
        if grant.route != self.route
            || grant.policy.timeout_ms > self.timeout_ms
            || grant.epoch != self.epoch
            || grant.pin != self.record.pin()?
        {
            return Err(Error::AccessDenied.into());
        }
        Ok(())
    }

    fn page(
        &self,
        grant: &Grant,
        attempt: &SessionId,
        deadline: i64,
        sweep: &Sweep,
    ) -> Result<Value> {
        let query = sweep.query(
            self.source,
            &self.record,
            attempt.clone(),
            grant.policy.page_items,
        )?;
        Ok(
            json!({"kind":"read","attempt":attempt,"deadline_ms":deadline,"query":query,"sweep":sweep}),
        )
    }
}

impl Team {
    async fn attention_authority<'a>(
        &self,
        scope: &Scope,
        host: &'a Host,
    ) -> Result<Authority<'a>> {
        let (source, record, desk) = self.reviewed_source(scope, host).await?;
        if !desk.attention_enabled {
            return Err(Error::AccessDenied.into());
        }
        Ok(Authority {
            source,
            record,
            route: digest(source)?,
            timeout_ms: host.timeout_ms,
            epoch: desk.attention_epoch,
        })
    }

    pub async fn attention(
        &self,
        principal: &PrincipalId,
        now: i64,
        host: Host,
        command: Command,
    ) -> Result<Value> {
        let scope = self.scheduler_scope(principal).await?;
        let mut state: State = source::load(self, &scope).await?;
        let occurrence = state.occurrence();
        let mut work = None;
        match command {
            Command::Control {
                control: Control::Read,
            } => {
                let mut reply = state.status();
                if let Some(task) = state.handoff.as_ref().and_then(|h| h.get("task")) {
                    let current = self.attention_context(&scope, now).await?;
                    let tasks = current["tasks"].as_array().ok_or(Error::InvalidRecord)?;
                    let actions = current["actions"].as_array().ok_or(Error::InvalidRecord)?;
                    reply["execution"] = json!({
                        "task":tasks.iter().find(|t| t["id"] == *task),
                        "actions":actions.iter().filter(|a| a["task"] == *task).collect::<Vec<_>>()
                    });
                }
                return Ok(reply);
            }
            Command::Control {
                control: Control::Pause { revision },
            } => {
                if revision != state.revision {
                    return Err(Error::RevisionConflict.into());
                }
                if matches!(state.phase, Phase::Running { .. }) {
                    state.stop(now, "paused_during_attempt")
                }
                state.phase = Phase::Paused;
            }
            Command::Control {
                control:
                    Control::Enable {
                        revision,
                        pin,
                        policy,
                    },
            } => {
                if revision != state.revision
                    || matches!(state.phase, Phase::Running { .. } | Phase::Waiting { .. })
                {
                    return Err(Error::RevisionConflict.into());
                }
                let authority = self.attention_authority(&scope, &host).await?;
                if pin != authority.record.pin()?
                    || policy.timeout_ms > host.timeout_ms
                    || policy.timeout_ms.get() > i32::MAX as u32
                    || policy.page_items.get() > 100
                    || policy.request_bytes.get() as usize > self.policy.request_bytes.get()
                {
                    return Err(Error::InvalidInput(
                        "Check attention limits and reviewed catalog pin".into(),
                    )
                    .into());
                }
                self.attention_targets(&scope, &pin, &policy).await?;
                if state.route.as_ref() != Some(&authority.route) {
                    state.coverage = None;
                    state.reviewed.clear();
                    state.deferred.clear();
                    state.last = None;
                    state.handoff = None;
                    state.route = Some(authority.route.clone());
                }
                state.phase = Phase::Waiting {
                    grant: Grant {
                        pin,
                        route: authority.route,
                        epoch: authority.epoch,
                        remaining: policy.attempts.get(),
                        policy,
                    },
                    due: now,
                };
            }
            Command::Poll => match std::mem::take(&mut state.phase) {
                Phase::Waiting { mut grant, due } if now >= due => {
                    if let Ok(authority) = self.attention_authority(&scope, &host).await
                        && authority.check(&grant).is_ok()
                    {
                        let attempt = SessionId::new(nanocode_platform::uuid_v7().to_string())?;
                        let deadline = now
                            .checked_add(i64::from(grant.policy.timeout_ms.get()))
                            .ok_or(Error::InvalidRecord)?;
                        let sweep = Sweep::default();
                        grant.remaining =
                            grant.remaining.checked_sub(1).ok_or(Error::InvalidRecord)?;
                        state.attempts =
                            state.attempts.checked_add(1).ok_or(Error::InvalidRecord)?;
                        work = Some(authority.page(&grant, &attempt, deadline, &sweep)?);
                        state.phase = Phase::Running {
                            grant,
                            attempt,
                            deadline,
                            stage: Stage::Reading {
                                digest: digest(&sweep)?,
                            },
                        };
                    } else {
                        state.stop(now, "authority_changed")
                    }
                }
                Phase::Running { deadline, .. } if now >= deadline => {
                    state.stop(now, "expired_without_confirmation")
                }
                other => {
                    state.phase = other;
                    return Ok(state.status());
                }
            },
            other => {
                let Phase::Running {
                    grant,
                    attempt,
                    deadline,
                    stage,
                } = std::mem::take(&mut state.phase)
                else {
                    return Err(Error::RevisionConflict.into());
                };
                let id = match &other {
                    Command::Check { attempt, .. }
                    | Command::Page { attempt, .. }
                    | Command::Dispatch { attempt, .. }
                    | Command::Finish { attempt, .. }
                    | Command::Fail { attempt } => attempt,
                    _ => return Err(Error::AccessDenied.into()),
                };
                if &attempt != id {
                    return Err(Error::RevisionConflict.into());
                }
                if matches!(other, Command::Fail { .. }) || now >= deadline {
                    state.stop(now, "unconfirmed_attempt");
                } else {
                    let authority = self.attention_authority(&scope, &host).await?;
                    authority.check(&grant)?;
                    match (other, stage) {
                        (Command::Check { target, .. }, stage) => {
                            if let Some(target) = target
                                && !matches!(&stage, Stage::Ready(pending) | Stage::Sent(pending) if pending.targets.contains(&target))
                            {
                                return Err(Error::AccessDenied.into());
                            }
                            if let Stage::Ready(pending) | Stage::Sent(pending) = stage
                                && digest(&self.attention_context(&scope, now).await?)?
                                    != pending.context
                            {
                                return Err(Error::RevisionConflict.into());
                            }
                            return Ok(json!({"authorized":true}));
                        }
                        (
                            Command::Page {
                                mut sweep,
                                status,
                                body,
                                ..
                            },
                            Stage::Reading { digest: expected },
                        ) => {
                            if digest(&sweep)? != expected
                                || body.len() > self.policy.request_bytes.get()
                            {
                                return Err(Error::RevisionConflict.into());
                            }
                            let read = sweep.read(
                                authority.source,
                                &authority.record,
                                attempt.clone(),
                                grant.policy.page_items,
                            )?;
                            match sweep.accept(&read, status, &body, now) {
                                Err(_) => state.stop(now, "unavailable_or_inconsistent_source"),
                                Ok(None) if sweep.pages() >= grant.policy.pages.get() as usize => {
                                    state.stop(now, "incomplete_page_budget")
                                }
                                Ok(None) => {
                                    work =
                                        Some(authority.page(&grant, &attempt, deadline, &sweep)?);
                                    state.phase = Phase::Running {
                                        grant,
                                        attempt,
                                        deadline,
                                        stage: Stage::Reading {
                                            digest: digest(&sweep)?,
                                        },
                                    };
                                }
                                Ok(Some(records)) => {
                                    let pass = Pass {
                                        scope: &scope,
                                        authority: &authority,
                                        attempt: &attempt,
                                        now,
                                        deadline,
                                    };
                                    if let Some((mut pending, mut dispatch)) = self
                                        .prepare_attention(&mut state, &pass, sweep, records)
                                        .await?
                                    {
                                        if !grant.policy.recent_sessions.is_empty() {
                                            pending.targets = self
                                                .attention_targets(
                                                    &scope,
                                                    &grant.pin,
                                                    &grant.policy,
                                                )
                                                .await?;
                                            dispatch["targets"] = json!(pending.targets);
                                            dispatch["instructions"] =
                                                json!(context::with_recent_sessions());
                                        }
                                        work = Some(dispatch);
                                        state.phase = Phase::Running {
                                            grant,
                                            attempt,
                                            deadline,
                                            stage: Stage::Ready(pending),
                                        };
                                    } else {
                                        state.complete(grant, now, "quiet", None)?;
                                    }
                                }
                            }
                        }
                        (Command::Dispatch { bytes, recent, .. }, Stage::Ready(mut pending))
                            if bytes <= grant.policy.request_bytes =>
                        {
                            if digest(&self.attention_context(&scope, now).await?)?
                                != pending.context
                            {
                                return Err(Error::RevisionConflict.into());
                            }
                            recent::check_receipts(&pending.targets, &recent)?;
                            pending.recent = recent;
                            state.requests =
                                state.requests.checked_add(1).ok_or(Error::InvalidRecord)?;
                            state.phase = Phase::Running {
                                grant,
                                attempt,
                                deadline,
                                stage: Stage::Sent(pending),
                            };
                        }
                        (Command::Finish { report, .. }, Stage::Sent(mut pending)) => {
                            let pass = Pass {
                                scope: &scope,
                                authority: &authority,
                                attempt: &attempt,
                                now,
                                deadline,
                            };
                            let recent = std::mem::take(&mut pending.recent);
                            self.finish_attention(&mut state, &pass, grant, pending, report)
                                .await?;
                            if !recent.is_empty() {
                                state.last.as_mut().ok_or(Error::InvalidRecord)?["recent_sessions"] =
                                    json!(recent);
                            }
                        }
                        _ => return Err(Error::AccessDenied.into()),
                    }
                }
            }
        }
        if let Some(occurrence) = occurrence
            && !matches!(state.phase, Phase::Running { .. })
        {
            let last = state.last.as_mut().ok_or(Error::InvalidRecord)?;
            last["occurrence"] = occurrence;
            if !last["task"].is_null() {
                state.handoff = Some(last.clone());
            }
        }
        state.revision = state.revision.checked_add(1).ok_or(Error::InvalidRecord)?;
        source::save(self, &scope, state.revision, &state).await?;
        let mut reply = state.status();
        reply["work"] = json!(work);
        Ok(reply)
    }
}

struct Pass<'a> {
    scope: &'a Scope,
    authority: &'a Authority<'a>,
    attempt: &'a SessionId,
    now: i64,
    deadline: i64,
}
