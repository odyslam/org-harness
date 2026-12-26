pub mod observation;
mod review;
use super::{
    source::{self, Host, digest},
    *,
};
use org_harness_runtime::{
    catalog::{Catalog, CatalogPin, CatalogRecord, Guide},
    evidence::github::{Sample, Source, Sweep},
    memory::hosted::publication::{self, Audience, ReviewedCopy},
    procedures::Procedure,
};
use review::Review;
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Control {
    Read,
    Start {
        revision: u64,
        pin: CatalogPin,
        account: AccountId,
        configuration: Revision,
        policy: Policy,
    },
    Discard {
        revision: u64,
    },
    EditMemory {
        revision: u64,
        copy: Box<ReviewedCopy>,
    },
    ApproveMemory {
        revision: u64,
    },
    EditGuide {
        revision: u64,
        copy: Guide,
        select: bool,
    },
    ApproveGuide {
        revision: u64,
    },
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Control {
        control: Control,
    },
    Check {
        attempt: SessionId,
    },
    Page {
        attempt: SessionId,
        status: u16,
        body: String,
    },
    Dispatch {
        attempt: SessionId,
        bytes: NonZeroU32,
    },
    Finish {
        attempt: SessionId,
        report: Value,
        titles: Vec<String>,
    },
    Fail {
        attempt: SessionId,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    items: NonZeroU32,
    request_bytes: NonZeroU32,
    timeout_ms: NonZeroU32,
}

#[derive(Serialize, Deserialize, Default)]
struct State {
    revision: u64,
    #[serde(flatten)]
    phase: Phase,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Phase {
    #[default]
    Idle,
    Running {
        run: Box<Run>,
        stage: Stage,
    },
    Review {
        review: Box<Review>,
    },
    Quiet {
        at_ms: i64,
        sampled: usize,
        total: usize,
    },
    Incomplete {
        attempt: SessionId,
        reason: String,
        reserved: bool,
    },
}

#[derive(Serialize, Deserialize)]
struct Run {
    attempt: SessionId,
    grant: Grant,
    deadline_ms: i64,
    policy: Policy,
}

#[derive(Serialize, Deserialize)]
struct Grant {
    account: AccountId,
    configuration: Revision,
    pin: CatalogPin,
    route: String,
    epoch: u64,
    membership: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "stage", rename_all = "snake_case")]
enum Stage {
    Reading,
    Ready { sample: Coverage },
    Reserved { sample: Coverage },
}

#[derive(Serialize, Deserialize)]
struct Coverage {
    account: AccountId,
    configuration: Revision,
    at_ms: i64,
    total: usize,
    issues: BTreeMap<String, Vec<String>>,
    title_digest: String,
}

impl Coverage {
    fn quiet(self) -> Phase {
        Phase::Quiet {
            at_ms: self.at_ms,
            sampled: self.issues.len(),
            total: self.total,
        }
    }
}

struct Access<'a> {
    source: &'a Source,
    record: CatalogRecord,
    epoch: u64,
    membership: u64,
}

impl Grant {
    fn check(&self, access: &Access<'_>) -> Result<()> {
        if self.membership != access.membership
            || self.epoch != access.epoch
            || self.pin != access.record.pin()?
            || self.route != digest(access.source)?
            || &self.account != access.source.account()
            || &self.configuration != access.source.configuration()
        {
            return Err(Error::AccessDenied.into());
        }
        Ok(())
    }
}

impl State {
    fn check(&self, revision: u64) -> Result<()> {
        if revision != self.revision {
            return Err(Error::RevisionConflict.into());
        }
        Ok(())
    }

    fn stop(&mut self, reason: &str) -> Result<()> {
        let Phase::Running { run, stage } = &self.phase else {
            return Err(Error::RevisionConflict.into());
        };
        self.phase = Phase::Incomplete {
            attempt: run.attempt.clone(),
            reason: reason.into(),
            reserved: matches!(stage, Stage::Reserved { .. }),
        };
        Ok(())
    }

    fn reply(&self, work: Option<Value>) -> Result<Value> {
        let mut value = serde_json::to_value(self)?;
        value["work"] = json!(work);
        Ok(value)
    }

    fn begin(
        &mut self,
        now: i64,
        grant: Grant,
        policy: Policy,
        access: &Access<'_>,
    ) -> Result<Value> {
        grant.check(access)?;
        let attempt = SessionId::new(nanocode_platform::uuid_v7().to_string())?;
        let deadline_ms = now
            .checked_add(i64::from(policy.timeout_ms.get()))
            .ok_or(Error::InvalidRecord)?;
        let query = access.source.sample_query(policy.items)?;
        let work = json!({"kind":"read","query":query,"attempt":attempt,"deadline_ms":deadline_ms});
        let run = Box::new(Run {
            grant,
            attempt,
            deadline_ms,
            policy,
        });
        self.phase = Phase::Running {
            run,
            stage: Stage::Reading,
        };
        Ok(work)
    }

    fn advance(
        &mut self,
        now: i64,
        access: &Access<'_>,
        command: Command,
    ) -> Result<Option<Value>> {
        let Phase::Running { run, stage } = std::mem::take(&mut self.phase) else {
            return Err(Error::RevisionConflict.into());
        };
        match (command, stage) {
            (Command::Page { status, body, .. }, Stage::Reading) => {
                let read = Sweep::default().read(
                    access.source,
                    &access.record,
                    run.attempt.clone(),
                    run.policy.items,
                )?;
                let Sample {
                    records,
                    titles,
                    total,
                } = match read.sample(status, &body, now) {
                    Ok(page) => page,
                    Err(_) => {
                        self.phase = Phase::Incomplete {
                            attempt: run.attempt,
                            reason: "unavailable_or_inconsistent_source".into(),
                            reserved: false,
                        };
                        return Ok(None);
                    }
                };
                let sample = Coverage {
                    account: run.grant.account.clone(),
                    configuration: run.grant.configuration.clone(),
                    at_ms: now,
                    total,
                    issues: records
                        .iter()
                        .map(|r| (r.id.clone(), r.provenance.clone()))
                        .collect(),
                    title_digest: digest(&titles)?,
                };
                if records.len() < 2 {
                    self.phase = sample.quiet();
                    return Ok(None);
                }
                let work =
                    review::inference(&run, &records, titles, total, &access.record.catalog)?;
                self.phase = Phase::Running {
                    run,
                    stage: Stage::Ready { sample },
                };
                return Ok(Some(work));
            }
            (Command::Dispatch { bytes, .. }, Stage::Ready { sample })
                if bytes <= run.policy.request_bytes =>
            {
                self.phase = Phase::Running {
                    run,
                    stage: Stage::Reserved { sample },
                };
            }

            (Command::Finish { report, titles, .. }, Stage::Reserved { sample }) => {
                if report["request_id"] != json!(run.attempt)
                    || report["status"] != "completed"
                    || digest(&titles)? != sample.title_digest
                {
                    return Err(Error::RevisionConflict.into());
                }
                let text = report["ok"]["message"]
                    .as_str()
                    .ok_or(Error::InvalidRecord)?;
                self.phase = match review::decide(text, &titles, &sample)? {
                    None => sample.quiet(),
                    Some(proposal) => Phase::Review {
                        review: Box::new(Review::new(run.grant, sample, proposal, access)?),
                    },
                };
            }
            _ => return Err(Error::RevisionConflict.into()),
        }
        Ok(None)
    }
}

impl Team {
    async fn learning_access<'a>(
        &self,
        scope: &Scope,
        host: &'a Host,
        membership: u64,
    ) -> Result<Access<'a>> {
        let (source, record, desk) = self.reviewed_source(scope, host).await?;
        if !desk.learning_enabled {
            return Err(Error::AccessDenied.into());
        }
        Ok(Access {
            source,
            record,
            epoch: desk.learning_epoch,
            membership,
        })
    }

    pub async fn connection_learning(
        &self,
        principal: &PrincipalId,
        now: i64,
        host: Host,
        command: Command,
    ) -> Result<Value> {
        if !matches!(self.admission, Admission::Hosted) {
            return Err(Error::AccessDenied.into());
        }
        let org = self.directory.load().await?;
        let scope = org.access(principal)?.scope().clone();
        let key = ("connection_learning", &scope);
        let mut state: State = source::load(self, &key).await?;
        let mut work = None;
        if let Phase::Running { run, .. } = &state.phase
            && now >= run.deadline_ms
        {
            state.stop("expired_without_confirmation")?;
        } else {
            match command {
                Command::Control {
                    control: Control::Read,
                } => {
                    let grant = match &state.phase {
                        Phase::Running { run, .. } => Some(&run.grant),
                        Phase::Review { review } => Some(&review.grant),
                        _ => None,
                    };
                    if let Some(grant) = grant {
                        let active = self.learning_access(&scope, &host, org.revision).await;
                        if !active.is_ok_and(|access| grant.check(&access).is_ok()) {
                            return Ok(json!({"revision":state.revision,"status":"blocked"}));
                        }
                    }
                    return state.reply(None);
                }
                Command::Control {
                    control: Control::Discard { revision },
                } => {
                    state.check(revision)?;
                    state.phase = Phase::Idle;
                }
                Command::Control {
                    control:
                        Control::Start {
                            revision,
                            pin,
                            account,
                            configuration,
                            policy,
                        },
                } => {
                    state.check(revision)?;
                    if matches!(state.phase, Phase::Running { .. } | Phase::Review { .. }) {
                        return Err(Error::RevisionConflict.into());
                    }
                    if policy.timeout_ms > host.timeout_ms
                        || policy.timeout_ms.get() > i32::MAX as u32
                        || policy.request_bytes.get() as usize > self.policy.request_bytes.get()
                    {
                        return Err(Error::InvalidInput("Check learning limits".into()).into());
                    }
                    let access = self.learning_access(&scope, &host, org.revision).await?;
                    let grant = Grant {
                        pin,
                        account,
                        configuration,
                        epoch: access.epoch,
                        membership: org.revision,
                        route: digest(access.source)?,
                    };
                    work = Some(state.begin(now, grant, policy, &access)?);
                }
                Command::Control { control } => {
                    let Phase::Review { review } = &mut state.phase else {
                        return Err(Error::RevisionConflict.into());
                    };
                    let access = self.learning_access(&scope, &host, org.revision).await?;
                    review.grant.check(&access)?;
                    review
                        .control(self, &scope, state.revision, access, control)
                        .await?;
                }
                other => {
                    let Phase::Running { run, .. } = &state.phase else {
                        return Err(Error::RevisionConflict.into());
                    };
                    let id = match &other {
                        Command::Check { attempt }
                        | Command::Page { attempt, .. }
                        | Command::Dispatch { attempt, .. }
                        | Command::Finish { attempt, .. }
                        | Command::Fail { attempt } => attempt,
                        _ => return Err(Error::AccessDenied.into()),
                    };
                    if id != &run.attempt {
                        return Err(Error::RevisionConflict.into());
                    }
                    if matches!(other, Command::Fail { .. }) {
                        state.stop("unconfirmed_attempt")?;
                    } else {
                        let access = self.learning_access(&scope, &host, org.revision).await?;
                        run.grant.check(&access)?;
                        if run.policy.timeout_ms > host.timeout_ms {
                            return Err(Error::AccessDenied.into());
                        }
                        if matches!(other, Command::Check { .. }) {
                            return Ok(json!({"authorized":true}));
                        }
                        if let Command::Page { body, .. } = &other
                            && body.len() > self.policy.request_bytes.get()
                        {
                            return Err(Error::InvalidRecord.into());
                        }
                        work = state.advance(now, &access, other)?;
                    }
                }
            }
        }
        state.revision = state.revision.checked_add(1).ok_or(Error::InvalidRecord)?;
        source::save(self, &key, state.revision, &state).await?;
        state.reply(work)
    }
}
