use super::*;
use org_harness_runtime::conversation::{Conversation, TurnState};

const MAX_SESSIONS: usize = 10;
const MINIMUM_UNITS: usize = 100;
const WINDOW_UNITS: usize = 5_000;
const EXCERPT_CHARS: usize = 2_000;

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Target {
    session: SessionId,
    binding: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    target: Target,
    revision: u64,
    at_ms: Option<i64>,
    included: bool,
    clipped: bool,
    interrupted: usize,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Digest {
    receipt: Receipt,
    excerpt: Option<String>,
}

impl Team {
    pub(super) async fn attention_targets(
        &self,
        scope: &Scope,
        pin: &CatalogPin,
        policy: &Policy,
    ) -> Result<Vec<Target>> {
        let sessions = &policy.recent_sessions;
        if sessions.len() > MAX_SESSIONS {
            return Err(Error::InvalidInput(format!(
                "Select at most {MAX_SESSIONS} private sessions for attention"
            ))
            .into());
        }
        let mut targets = Vec::new();
        for (i, session) in sessions.iter().enumerate() {
            if sessions[..i].contains(session) {
                return Err(Error::RequestConflict.into());
            }
            let binding = self.foreground_binding(scope.principal(), session).await?;
            binding.authorize(scope)?;
            if binding.context().catalog() != Some(pin) {
                return Err(Error::BindingConflict.into());
            }
            targets.push(Target {
                session: session.clone(),
                binding: binding.context_digest()?,
            });
        }
        Ok(targets)
    }
}

impl Target {
    pub fn project(
        self,
        conversation: &Conversation,
        expected: Option<u64>,
    ) -> std::result::Result<Value, Error> {
        let binding = &conversation.binding;
        if self.session != *binding.session()
            || binding.context().task().as_str() != self.session.as_str()
            || binding
                .context()
                .scope()
                .principal()
                .as_str()
                .starts_with("space:")
            || binding.context().catalog().is_none()
            || self.binding != binding.context_digest()?
        {
            return Err(Error::BindingConflict);
        }
        if let Some(revision) = expected {
            if revision != conversation.revision
                || conversation
                    .turns
                    .iter()
                    .any(|t| matches!(t.state, TurnState::Running { .. }))
            {
                return Err(Error::RevisionConflict);
            }
            return Ok(json!({"verified":true}));
        }
        let mut at_ms = None;
        let mut interrupted = 0;
        let mut messages = Vec::new();
        for turn in &conversation.turns {
            let response = match &turn.state {
                TurnState::Completed { answer } => answer,
                TurnState::Waiting { question, .. } => question,
                TurnState::Interrupted { .. } => {
                    interrupted += 1;
                    continue;
                }
                TurnState::Running { .. } => return Err(Error::RevisionConflict),
            };
            at_ms = Some(turn.at_ms);
            messages.extend([turn.prompt.as_str(), response.as_str()]);
        }
        let (excerpt, clipped) = excerpt(messages);
        Ok(serde_json::to_value(Digest {
            receipt: Receipt {
                target: self,
                revision: conversation.revision,
                at_ms,
                included: excerpt.is_some(),
                clipped,
                interrupted,
            },
            excerpt,
        })?)
    }
}

fn excerpt(messages: Vec<&str>) -> (Option<String>, bool) {
    let mut remaining = WINDOW_UNITS;
    let mut parts = Vec::new();
    let mut clipped = false;
    for message in messages.into_iter().rev() {
        let text =
            message.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
        if text.is_empty() {
            continue;
        }
        let mut end = 0;
        for ch in text.chars() {
            let Some(left) = remaining.checked_sub(ch.len_utf16()) else {
                break;
            };
            remaining = left;
            end += ch.len_utf8();
        }
        if end != 0 {
            parts.push(&text[..end]);
        }
        if end < text.len() {
            clipped = true;
            break;
        }
    }
    parts.reverse();
    let mut text = parts.join("\n");
    if text.encode_utf16().count() < MINIMUM_UNITS {
        return (None, clipped);
    }
    if let Some((at, _)) = text.char_indices().nth(EXCERPT_CHARS) {
        text.truncate(at);
        text.push('…');
        clipped = true;
    }
    (Some(text), clipped)
}

impl Digest {
    fn matches(&self, target: &Target) -> bool {
        if &self.receipt.target != target {
            return false;
        }
        let Some(text) = self.excerpt.as_deref() else {
            return !self.receipt.included;
        };
        let count = text.chars().count();
        self.receipt.included
            && self.receipt.at_ms.is_some()
            && text.encode_utf16().count() >= MINIMUM_UNITS
            && (count <= EXCERPT_CHARS
                || (count == EXCERPT_CHARS + 1 && self.receipt.clipped && text.ends_with('…')))
    }
}

pub fn compose(
    prompt: &str,
    targets: &[Target],
    mut digests: Vec<Digest>,
) -> std::result::Result<Value, Error> {
    if targets.is_empty()
        || targets.len() > MAX_SESSIONS
        || digests.len() != targets.len()
        || targets
            .iter()
            .zip(&digests)
            .any(|(target, item)| !item.matches(target))
    {
        return Err(Error::BindingConflict);
    }
    let mut input: Value = serde_json::from_str(prompt)?;
    if !input.is_object() || input.get("recent_sessions").is_some() {
        return Err(Error::InvalidRecord);
    }
    let receipts: Vec<_> = digests.iter().map(|item| &item.receipt).collect();
    let checks = serde_json::to_value(receipts)?;
    digests.sort_by_key(|item| std::cmp::Reverse(item.receipt.at_ms));
    let mut entries = Vec::new();
    for item in digests {
        if let Some(text) = item.excerpt {
            let receipt = item.receipt;
            entries.push(json!({
                "session":receipt.target.session, "revision":receipt.revision,
                "at_ms":receipt.at_ms, "excerpt":text,
                "clipped":receipt.clipped, "interrupted":receipt.interrupted
            }));
        }
    }
    input["recent_sessions"] = json!({"selected":targets.len(),"entries":entries});
    Ok(json!({"prompt":input.to_string(),"recent":checks}))
}

pub(super) fn check_receipts(targets: &[Target], receipts: &[Receipt]) -> Result<()> {
    if targets.len() != receipts.len()
        || targets
            .iter()
            .zip(receipts)
            .any(|(target, item)| target != &item.target)
    {
        return Err(Error::BindingConflict.into());
    }
    Ok(())
}
