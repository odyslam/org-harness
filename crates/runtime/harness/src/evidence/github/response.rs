use super::*;

pub(super) type Failure = (SourceFailure, &'static str);
const SCHEMA: Failure = (
    SourceFailure::Schema,
    "Incomplete GitHub response. Check the source contract and refresh the issue list.",
);
const CHANGED: Failure = (
    SourceFailure::Unavailable,
    "Issue changed or disappeared. Refresh github_issues_list before using this evidence.",
);
const ACCESS: Failure = (
    SourceFailure::Permission,
    "Check the reviewed GitHub viewer, repository and read access. Review a new session after configuration changes.",
);

#[derive(Deserialize)]
struct Reply {
    viewer: Viewer,
    node: Repository,
}
#[derive(Deserialize)]
struct Viewer {
    id: String,
    login: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repository {
    id: String,
    name_with_owner: String,
    issues: Option<Issues>,
    issue: Option<Issue>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Issues {
    total_count: usize,
    page_info: PageInfo,
    nodes: Vec<Issue>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Issue {
    id: String,
    number: NonZeroU32,
    title: String,
    state: String,
    updated_at: String,
    url: String,
    body: Option<String>,
}

pub(super) struct Decoded {
    pub result: PageResult<CompactRecord>,
    pub inputs: Vec<Key>,
    pub total: Option<usize>,
    pub open: Vec<String>,
    pub titles: Vec<String>,
}

impl Read {
    pub(super) fn decode(&self, status: u16, body: &str) -> Result<Decoded, Failure> {
        match status {
            200 => (),
            401 => {
                return Err((
                    SourceFailure::Authentication,
                    "Reconnect the reviewed GitHub account and start a fresh read.",
                ));
            }
            403 | 404 => return Err(ACCESS),
            429 => {
                return Err((
                    SourceFailure::RateLimit,
                    "Wait for the GitHub rate limit to reset before starting a new read.",
                ));
            }
            _ => {
                return Err((
                    SourceFailure::Unavailable,
                    "GitHub read failed. Check connectivity and response size before starting a new read.",
                ));
            }
        }
        let mut value: Value = serde_json::from_str(body).map_err(|_| SCHEMA)?;
        if let Some(errors) = value.get("errors") {
            if errors
                .as_array()
                .is_some_and(|e| e.iter().any(|v| v["type"] == "RATE_LIMITED"))
            {
                return Err((
                    SourceFailure::RateLimit,
                    "Wait for the GitHub rate limit to reset before starting a new read.",
                ));
            }
            return Err((
                SourceFailure::Unavailable,
                "GitHub returned errors. Check access and refresh the issue list. Partial data withheld.",
            ));
        }
        let reply: Reply = serde_json::from_value(value.get_mut("data").ok_or(SCHEMA)?.take())
            .map_err(|_| SCHEMA)?;
        if reply.viewer.id != self.source.viewer_id
            || reply.viewer.login != self.source.login
            || reply.node.id != self.source.repository_id
            || reply.node.name_with_owner != self.source.repository
        {
            return Err(ACCESS);
        }
        let (issues, next, total) = match &self.selection {
            Selection::Page { first, after } => {
                let Issues {
                    total_count,
                    page_info,
                    nodes,
                } = reply.node.issues.ok_or(SCHEMA)?;
                if nodes.len() > first.get() as usize
                    || nodes.len() > total_count
                    || (after.is_none() && page_info.has_next_page != (total_count > nodes.len()))
                {
                    return Err(SCHEMA);
                }
                let next = if page_info.has_next_page {
                    let cursor = page_info.end_cursor.ok_or(SCHEMA)?;
                    if nodes.is_empty()
                        || cursor.trim().is_empty()
                        || Some(&cursor) == after.as_ref()
                    {
                        return Err(SCHEMA);
                    }
                    Some(cursor)
                } else {
                    None
                };
                (nodes, next, Some(total_count))
            }
            Selection::Issue(_) => (vec![reply.node.issue.ok_or(CHANGED)?], None, None),
        };
        let mut numbers = std::collections::BTreeSet::new();
        let mut inputs = vec![];
        let mut open = vec![];
        let mut titles = vec![];
        let mut records = vec![];
        for issue in issues {
            if !numbers.insert(issue.number)
                || issue.number.get() > i32::MAX as u32
                || issue.title.trim().is_empty()
                || issue.id.trim().is_empty()
                || issue.updated_at.trim().is_empty()
                || !matches!(issue.state.as_str(), "OPEN" | "CLOSED")
                || issue.url
                    != format!(
                        "https://github.com/{}/issues/{}",
                        self.source.repository, issue.number
                    )
            {
                return Err(SCHEMA);
            }
            if issue.state == "OPEN" {
                open.push(issue.id.clone());
            }
            let key = Key {
                id: issue.id.clone(),
                number: issue.number,
                updated_at: issue.updated_at.clone(),
            };
            let mut summary = format!("#{} [{}] {}", issue.number, issue.state, issue.title);
            let mut omissions = vec!["comments and linked content".into()];
            let detail = match &self.selection {
                Selection::Page { .. } => {
                    omissions.push("issue body".into());
                    inputs.push(key);
                    Detail::Available {
                        capability: CapabilityId::new(READ).map_err(|_| SCHEMA)?,
                        source_id: issue.id.clone(),
                    }
                }
                Selection::Issue(expected) => {
                    if expected != &key {
                        return Err(CHANGED);
                    }
                    summary.push_str("\n\n");
                    summary.push_str(&issue.body.ok_or(SCHEMA)?);
                    Detail::Unavailable{reason:"Issue body included. Comments and linked content are outside this source.".into()}
                }
            };
            titles.push(issue.title);
            records.push(CompactRecord {
                id: issue.id,
                summary,
                provenance: vec![issue.url, issue.updated_at],
                omissions,
                detail,
            });
        }
        Ok(Decoded {
            result: PageResult::Available { records, next },
            inputs,
            total,
            open,
            titles,
        })
    }
}
