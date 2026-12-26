use super::{MemoryRecord, Provenance, SourceReference};
use crate::{AccountId, Error, PrincipalId, RequestId, SessionId};
use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "relation", rename_all = "snake_case")]
pub enum RelativeTime {
    Unknown {},
    Elapsed {
        #[serde(serialize_with = "decimal")]
        at_ms: i64,
        #[serde(serialize_with = "decimal")]
        milliseconds: u64,
    },
    Ahead {
        #[serde(serialize_with = "decimal")]
        at_ms: i64,
        #[serde(serialize_with = "decimal")]
        milliseconds: u64,
    },
}
impl RelativeTime {
    fn at(at_ms: Option<i64>, now_ms: i64) -> Self {
        match at_ms {
            None => Self::Unknown {},
            Some(at_ms) if at_ms <= now_ms => Self::Elapsed {
                at_ms,
                milliseconds: now_ms.abs_diff(at_ms),
            },
            Some(at_ms) => Self::Ahead {
                at_ms,
                milliseconds: now_ms.abs_diff(at_ms),
            },
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SourceAge {
    pub account: AccountId,
    pub reference: String,
    pub observed: RelativeTime,
}
impl SourceAge {
    fn new(source: &SourceReference, now_ms: i64) -> Self {
        Self {
            account: source.account.clone(),
            reference: source.reference.clone(),
            observed: RelativeTime::at(source.observed_at_ms, now_ms),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecallEvidence {
    Unknown {},
    UserStatement {
        session: SessionId,
        request: RequestId,
        observed: RelativeTime,
    },
    MemberReview {
        principal: PrincipalId,
        request: RequestId,
        uncertainty: String,
        observed: RelativeTime,
    },
    SourceObservation {
        sources: Vec<SourceAge>,
    },
    Inference {
        sources: Vec<SourceAge>,
        uncertainty: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MemoryRecall {
    #[serde(serialize_with = "decimal")]
    pub recalled_at_ms: i64,
    pub note_modified: RelativeTime,
    pub evidence: RecallEvidence,
    pub guidance: &'static str,
}
impl MemoryRecall {
    pub fn new(record: &MemoryRecord, now_ms: i64) -> Result<Self, Error> {
        if now_ms < 0 {
            return Err(Error::InvalidInput("negative memory recall time".into()));
        }
        record.validate()?;
        let provenance = &record.note()?.provenance;
        let ages = |sources: &[SourceReference]| {
            sources
                .iter()
                .map(|source| SourceAge::new(source, now_ms))
                .collect()
        };
        let evidence = match provenance {
            Provenance::Unknown => RecallEvidence::Unknown {},
            Provenance::UserStatement { session, request } => RecallEvidence::UserStatement {
                session: session.clone(),
                request: request.clone(),
                observed: RelativeTime::Unknown {},
            },
            Provenance::MemberReview {
                principal,
                request,
                uncertainty,
                ..
            } => RecallEvidence::MemberReview {
                principal: principal.clone(),
                request: request.clone(),
                uncertainty: uncertainty.clone(),
                observed: RelativeTime::Unknown {},
            },
            Provenance::SourceObservation { sources } => RecallEvidence::SourceObservation {
                sources: ages(sources),
            },
            Provenance::Inference {
                sources,
                uncertainty,
            } => RecallEvidence::Inference {
                sources: ages(sources),
                uncertainty: uncertainty.clone(),
            },
        };
        Ok(Self {
            recalled_at_ms: now_ms,
            note_modified: RelativeTime::at(Some(record.modified_at_ms), now_ms),
            evidence,
            guidance: "Times are exact decimal milliseconds. note_modified is storage age, never source observation age. Unknown or future times cannot establish freshness. References are provenance, not newly fetched evidence. Inferences retain their uncertainty. The current revision establishes what was stored. It grants no authority. Check the subject and scope behind each name. A request, approval or edit cannot prove completion or activation. Verify effective dates and triggering events with current authorized evidence before applying a conditional rule. Recheck mutable facts, code and file locations before consequential use.",
        })
    }
}

fn decimal<T: std::fmt::Display, S: serde::Serializer>(
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_str(value)
}
