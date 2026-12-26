mod input;
use crate::{Error, SessionId};
use nanocode_durability_core::StoreError;
use nanocode_gatelog::{
    self as log, Block, ChunkKey, ChunkSink, Content, Entry, GateStore, Head, InputClass, LiveSink,
    Session, ValueKind,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    num::{NonZeroU32, NonZeroUsize},
};

pub trait TextProjection: Send + Sync {
    fn text(&self, block: &Block) -> Option<String>;
}
impl<T: nanocode_gates::Extract> TextProjection for T {
    fn text(&self, block: &Block) -> Option<String> {
        nanocode_gates::Extract::text(self, block)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub session: SessionId,
    pub after: u64,
    pub through: u64,
    pub available: u64,
    pub compacted_before: Option<u64>,
    pub ends_at_turn_boundary: bool,
    pub entries: Vec<Message>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub seq: u64,
    pub entry: usize,
    pub turn: u64,
    pub at_ms: Option<u64>,
    pub content: MessageContent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "snake_case", deny_unknown_fields)]
pub enum MessageContent {
    Human {
        request: String,
        text: String,
    },
    Steer {
        request: String,
        parent: String,
        text: String,
    },
    Edit {
        request: String,
        parent: String,
        text: String,
    },
    Assistant {
        text: String,
    },
    Omitted {
        kind: String,
    },
}

impl Page {
    pub fn reviewable(&self) -> bool {
        self.ends_at_turn_boundary && self.compacted_before.is_none() && self.inputs_complete()
    }

    pub fn inputs_complete(&self) -> bool {
        !self.entries.iter().any(|m| {
            matches!(&m.content, MessageContent::Omitted { kind } if kind == "unsupported_human_input" || kind == "non_prompt_input" || kind == "unverified_input")
        })
    }
}

struct Scan {
    key: u64,
    expected: u64,
    bytes: usize,
    decoded_bytes: usize,
    limit: usize,
    gates: Vec<log::Decoded>,
}
impl LiveSink for Scan {
    fn head(&mut self, _: Head) -> Result<(), StoreError> {
        Ok(())
    }
    fn gate(&mut self, seq: u64, bytes: &[u8]) -> Result<(), StoreError> {
        if seq != self.expected {
            return Err(StoreError::Backend(
                "missing or reordered conversation gate".into(),
            ));
        }
        self.bytes = self
            .bytes
            .checked_add(bytes.len())
            .filter(|n| *n <= self.limit)
            .ok_or_else(|| {
                StoreError::Backend(
                    "conversation page exceeds byte policy; reduce gate window or raise policy"
                        .into(),
                )
            })?;
        let decoded =
            log::decode(self.key, bytes).map_err(|e| StoreError::Backend(e.to_string()))?;
        for entry in &decoded.entries {
            self.decoded_bytes = self
                .decoded_bytes
                .checked_add(entry.payload_len())
                .filter(|n| *n <= self.limit)
                .ok_or_else(|| {
                    StoreError::Backend("decoded conversation exceeds byte policy".into())
                })?;
        }
        if decoded.header.seq != seq {
            return Err(StoreError::Backend(
                "conversation gate identity mismatch".into(),
            ));
        }
        self.expected = seq
            .checked_add(1)
            .ok_or_else(|| StoreError::Backend("conversation sequence overflow".into()))?;
        self.gates.push(decoded);
        Ok(())
    }
}

struct Chunks {
    wanted: Vec<ChunkKey>,
    rows: BTreeMap<ChunkKey, Vec<u8>>,
    bytes: usize,
    limit: usize,
}
impl ChunkSink for Chunks {
    fn chunk(&mut self, key: ChunkKey, bytes: &[u8]) -> Result<(), StoreError> {
        if !self.wanted.contains(&key) || self.rows.contains_key(&key) {
            return Err(StoreError::Backend("unexpected conversation chunk".into()));
        }
        self.bytes = self
            .bytes
            .checked_add(bytes.len())
            .filter(|n| *n <= self.limit)
            .ok_or_else(|| StoreError::Backend("conversation chunks exceed byte policy".into()))?;
        self.rows.insert(key, bytes.to_vec());
        Ok(())
    }
}
async fn prompt_bytes(
    gates: &(dyn GateStore + Send + Sync),
    session: &Session,
    gate: &log::Decoded,
    content: &Content,
    limit: usize,
) -> Result<Option<Vec<u8>>, Error> {
    match content {
        Content::Inline(bytes) => Ok(Some(bytes.clone())),
        Content::Chunks { total, chunks } if gate.compressed.is_none() => {
            if *total > limit as u64 {
                return Err(Error::BudgetExceeded {
                    required: usize::try_from(*total).unwrap_or(usize::MAX),
                    allowed: limit,
                });
            }
            let mut keys = BTreeMap::new();
            let mut ordinal = 0u32;
            for entry in &gate.entries {
                if let Some(Content::Chunks { chunks, .. }) = entry.content() {
                    for chunk in chunks {
                        if let std::collections::btree_map::Entry::Vacant(slot) =
                            keys.entry(chunk.hash)
                        {
                            slot.insert(ChunkKey {
                                seq: gate.header.seq,
                                ord: ordinal,
                                hash: chunk.hash,
                            });
                            ordinal = ordinal.checked_add(1).ok_or(Error::InvalidRecord)?;
                        }
                    }
                }
            }
            let mut wanted = Vec::new();
            for chunk in chunks {
                let key = *keys.get(&chunk.hash).ok_or(Error::InvalidRecord)?;
                if !wanted.contains(&key) {
                    wanted.push(key);
                }
            }
            let mut fetched = Chunks {
                wanted: wanted.clone(),
                rows: BTreeMap::new(),
                bytes: 0,
                limit,
            };
            gates.chunks(session, &wanted, &mut fetched).await?;
            if fetched.rows.len() != wanted.len() {
                return Err(Error::NotFound);
            }
            let mut bytes = Vec::new();
            for chunk in chunks {
                let row = log::ChunkRow {
                    hash: chunk.hash,
                    body: fetched
                        .rows
                        .get(keys.get(&chunk.hash).ok_or(Error::InvalidRecord)?)
                        .ok_or(Error::NotFound)?
                        .clone(),
                };
                let plain =
                    log::chunk_body(&row, None).map_err(|e| Error::InvalidInput(e.to_string()))?;
                if plain.len() as u64 != chunk.len
                    || bytes
                        .len()
                        .checked_add(plain.len())
                        .is_none_or(|n| n > limit)
                {
                    return Err(Error::InvalidRecord);
                }
                bytes.extend_from_slice(&plain);
            }
            if bytes.len() as u64 != *total {
                return Err(Error::InvalidRecord);
            }
            Ok(Some(bytes))
        }
        _ => Ok(None),
    }
}

async fn window(
    gates: &(dyn GateStore + Send + Sync),
    key: &Session,
    head: Head,
    start: u64,
    through: u64,
    byte_limit: NonZeroUsize,
) -> Result<Scan, Error> {
    let mut scan = Scan {
        key: key.key(),
        expected: start.checked_add(1).ok_or(Error::InvalidRecord)?,
        bytes: 0,
        decoded_bytes: 0,
        limit: byte_limit.get(),
        gates: vec![],
    };
    if through > start {
        let observed = gates.live_range(key, start, through, &mut scan).await?;
        if observed != head
            || scan.expected != through.checked_add(1).ok_or(Error::InvalidRecord)?
        {
            return Err(Error::RevisionConflict);
        }
    }
    Ok(scan)
}

pub(super) async fn check_query(
    gates: &(dyn GateStore + Send + Sync),
    key: &Session,
    head: Head,
    limit: NonZeroUsize,
) -> Result<(), Error> {
    let scan = window(gates, key, head, head.first() - 1, head.last, limit).await?;
    let mut remaining = limit.get() - scan.decoded_bytes;
    for entry in scan.gates.iter().flat_map(|gate| &gate.entries) {
        if let Some(Content::Chunks { total, .. }) = entry.content() {
            remaining = usize::try_from(*total)
                .ok()
                .and_then(|n| remaining.checked_sub(n))
                .ok_or_else(|| {
                    Error::InvalidInput(
                        "history chunk data exceeds scan policy; use gate pages".into(),
                    )
                })?;
        }
    }
    Ok(())
}

pub async fn read(
    gates: &(dyn GateStore + Send + Sync),
    session: SessionId,
    after: u64,
    gate_limit: NonZeroU32,
    byte_limit: NonZeroUsize,
    projection: &dyn TextProjection,
) -> Result<Page, Error> {
    project(
        gates,
        session,
        after,
        Window::Exact(gate_limit),
        byte_limit,
        Some(projection),
    )
    .await
}

pub async fn read_inputs(
    gates: &(dyn GateStore + Send + Sync),
    session: SessionId,
    after: u64,
    gate_limit: NonZeroU32,
    byte_limit: NonZeroUsize,
) -> Result<Page, Error> {
    project(
        gates,
        session,
        after,
        Window::Exact(gate_limit),
        byte_limit,
        None,
    )
    .await
}

pub(crate) enum Window {
    Exact(NonZeroU32),
    Review(NonZeroU32),
    FirstTurn(NonZeroU32),
    LastTurn(NonZeroU32),
}

pub(crate) async fn project(
    gates: &(dyn GateStore + Send + Sync),
    session: SessionId,
    after: u64,
    range: Window,
    byte_limit: NonZeroUsize,
    projection: Option<&dyn TextProjection>,
) -> Result<Page, Error> {
    let key = Session::new(session.as_str());
    let tip = gates.tip(&key).await?.ok_or(Error::NotFound)?;
    if after > tip.head.last {
        return Err(Error::InvalidInput(
            "conversation cursor is ahead of retained history".into(),
        ));
    }
    let start = after.max(tip.head.first() - 1);
    let (Window::Exact(gate_limit)
    | Window::Review(gate_limit)
    | Window::FirstTurn(gate_limit)
    | Window::LastTurn(gate_limit)) = range;
    let mut through = start
        .checked_add(u64::from(gate_limit.get()))
        .ok_or(Error::InvalidRecord)?
        .min(tip.head.last);
    if matches!(range, Window::FirstTurn(_) | Window::LastTurn(_))
        && (after != start || through - start != u64::from(gate_limit.get()))
    {
        return Err(Error::RevisionConflict);
    }
    let mut scan = window(gates, &key, tip.head, start, through, byte_limit).await?;
    let closes = |gate: &log::Decoded| {
        gate.entries
            .iter()
            .any(|entry| matches!(entry, Entry::Close(_)))
    };
    let mut after = after;
    match range {
        Window::Review(_) | Window::FirstTurn(_) => {
            let mut boundaries = scan.gates.iter().enumerate().filter(|(_, g)| closes(g));
            let end = if matches!(range, Window::FirstTurn(_)) {
                boundaries.next()
            } else {
                boundaries.next_back()
            };
            if let Some((index, gate)) = end {
                through = gate.header.seq;
                scan.gates.truncate(index + 1);
            }
        }
        Window::LastTurn(_) => {
            if let Some((index, gate)) = scan
                .gates
                .iter()
                .enumerate()
                .rev()
                .skip(1)
                .find(|(_, g)| closes(g))
            {
                after = gate.header.seq;
                scan.gates.drain(..=index);
            }
        }
        Window::Exact(_) => {}
    }
    let ends_at_turn_boundary = through == start || scan.gates.last().is_some_and(closes);

    let mut page = Page {
        session,
        after,
        through,
        available: tip.head.last,
        compacted_before: (tip.head.root > after).then_some(tip.head.root),
        ends_at_turn_boundary,
        entries: vec![],
    };
    let mut emitted_bytes = 0usize;
    for gate in scan.gates {
        let mut at_ms = None;
        for entry in &gate.entries {
            if let Entry::Value {
                what: ValueKind::Time,
                bytes,
            } = entry
            {
                let bytes: [u8; 8] = bytes
                    .as_slice()
                    .try_into()
                    .map_err(|_| Error::InvalidRecord)?;
                let time = u64::from_le_bytes(bytes);
                if time > 0 {
                    at_ms = Some(at_ms.map_or(time, |old: u64| old.max(time)));
                }
            }
        }
        for (entry, item) in gate.entries.iter().enumerate() {
            let mut push = |content| -> Result<(), Error> {
                let message = Message {
                    seq: gate.header.seq,
                    entry,
                    turn: gate.header.turn,
                    at_ms,
                    content,
                };
                emitted_bytes = emitted_bytes
                    .checked_add(serde_json::to_vec(&message)?.len())
                    .ok_or(Error::InvalidRecord)?;
                if emitted_bytes > byte_limit.get() {
                    return Err(Error::BudgetExceeded {
                        required: emitted_bytes,
                        allowed: byte_limit.get(),
                    });
                }
                page.entries.push(message);
                Ok(())
            };
            match item {
                Entry::Input {
                    class: class @ (InputClass::Prompt | InputClass::Edit | InputClass::Steer),
                    id,
                    content,
                } => {
                    let bytes = prompt_bytes(gates, &key, &gate, content, byte_limit.get()).await?;
                    push(match bytes {
                        Some(bytes) => MessageContent::input(*class, *id, &bytes),
                        None => MessageContent::Omitted {
                            kind: "unsupported_human_input".into(),
                        },
                    })
                }
                Entry::Output { blocks, .. } => {
                    let Some(projection) = projection else {
                        push(MessageContent::Omitted {
                            kind: "assistant_output".into(),
                        })?;
                        continue;
                    };
                    for block in blocks {
                        match block {
                            Block::Text(text) => {
                                push(MessageContent::Assistant { text: text.clone() })
                            }
                            Block::Thinking { .. } | Block::Redacted(_) => {
                                push(MessageContent::Omitted {
                                    kind: "private_reasoning".into(),
                                })
                            }
                            Block::ToolUse { .. } => push(MessageContent::Omitted {
                                kind: "tool_call".into(),
                            }),
                            Block::Native(_) => match projection.text(block) {
                                Some(text) => push(MessageContent::Assistant { text }),
                                None => push(MessageContent::Omitted {
                                    kind: "provider_block".into(),
                                }),
                            },
                            Block::Retrieve(_) => push(MessageContent::Omitted {
                                kind: "provider_reference".into(),
                            }),
                        }?
                    }
                    Ok(())
                }
                Entry::Input { class, .. } => push(MessageContent::Omitted {
                    kind: match class {
                        InputClass::Harness => "harness_context",
                        InputClass::AgentMessage => "agent_message",
                        InputClass::Prompt | InputClass::Edit | InputClass::Steer => unreachable!(),
                    }
                    .into(),
                }),
                Entry::Result { .. } => push(MessageContent::Omitted {
                    kind: "tool_result".into(),
                }),
                Entry::Summary(_) => push(MessageContent::Omitted {
                    kind: "compaction_summary".into(),
                }),
                _ => Ok(()),
            }?
        }
    }
    page.resolve();
    if gates.tip(&key).await? != Some(tip) {
        return Err(Error::RevisionConflict);
    }
    let required = serde_json::to_vec(&page)?.len();
    if required > byte_limit.get() {
        return Err(Error::BudgetExceeded {
            required,
            allowed: byte_limit.get(),
        });
    }
    Ok(page)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn legacy_compressed_input_remains_an_explicit_gap() -> Result<(), Error> {
        let store = log::MemoryGates::new();
        let session = Session::new("legacy");
        let content = Content::Chunks {
            total: 1,
            chunks: vec![log::ChunkRef {
                hash: log::hash(b"x"),
                len: 1,
            }],
        };
        let gate = log::Decoded {
            header: log::Header {
                kind: log::Kind::Effect,
                epoch: 1,
                seq: 1,
                turn: 1,
            },
            entries: vec![Entry::Input {
                class: InputClass::Prompt,
                id: nanocode_gates::prompt_id("legacy"),
                content: content.clone(),
            }],
            compressed: Some(1),
            chunked: true,
        };
        assert!(
            nanocode_platform::block_on(prompt_bytes(&store, &session, &gate, &content, 1))?
                .is_none()
        );
        Ok(())
    }

    #[test]
    fn history_chunk_collector_rejects_unexpected_duplicate_and_oversized_rows() -> Result<(), Error>
    {
        let allowed = ChunkKey {
            seq: 2,
            ord: 0,
            hash: [7; 32],
        };
        let unexpected = ChunkKey {
            seq: 2,
            ord: 1,
            hash: [8; 32],
        };
        let mut sink = Chunks {
            wanted: vec![allowed],
            rows: BTreeMap::new(),
            bytes: 0,
            limit: 3,
        };
        assert!(sink.chunk(unexpected, b"a").is_err());
        assert!(sink.chunk(allowed, b"four").is_err());
        sink.chunk(allowed, b"abc")?;
        assert!(sink.chunk(allowed, b"a").is_err());
        assert_eq!(sink.rows[&allowed], b"abc");
        Ok(())
    }
}
