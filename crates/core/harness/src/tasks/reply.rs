use super::*;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplyWait {
    pub action: crate::ActionId,
    pub verified_revision: u64,
    pub connection_revision: crate::Revision,
    pub parent_digest: String,
    pub armed_at_ms: i64,
    pub expires_at_ms: i64,
}

impl ReplyWait {
    pub(super) fn validate(&self) -> Result<(), Error> {
        time(self.armed_at_ms)?;
        const JS_MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;
        if self.expires_at_ms <= self.armed_at_ms
            || self.expires_at_ms > JS_MAX_SAFE_INTEGER
            || self.verified_revision == 0
        {
            return Err(Error::InvalidInput(
                "a reply watch needs a verified message and a future deadline".into(),
            ));
        }
        text(&self.parent_digest)
    }

    pub(super) fn check_reply(&self, digest: &str, at: i64) -> Result<(), Error> {
        if digest == self.parent_digest || !(self.armed_at_ms..self.expires_at_ms).contains(&at) {
            return Err(Error::RequestConflict);
        }
        text(digest)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplyObservation {
    pub task: TaskId,
    pub session: SessionId,
    pub revision: u64,
    pub action: crate::ActionId,
    pub verified_revision: u64,
    pub account: AccountId,
    pub connection_revision: crate::Revision,
    pub in_reply_to: String,
    pub provider_id: String,
    pub received_at_ms: i64,
}

pub(super) fn digest(id: &str) -> Result<String, Error> {
    text(id)?;
    Ok(nanocode_digest::blake3(id.as_bytes()).to_hex().to_string())
}
