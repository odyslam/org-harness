use super::{CompactRecord, Detail, PageResult, SourcePage, SourceReader, validate_compact_page};
use crate::{
    AccountId, Error, Revision, Scope,
    catalog::{Account, CatalogRecord, Health},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU32,
};

const QUERY: &str = "query AttentionTeam($team:String!,$first:Int!,$after:String){viewer{id} team(id:$team){id key organization{id urlKey} issues(first:$first,after:$after,includeArchived:false,includeSubTeams:false){pageInfo{hasNextPage endCursor} nodes{id identifier title updatedAt url team{id} state{type}}}}}";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    scope: Scope,
    pub account: AccountId,
    configuration: Revision,
    viewer_id: String,
    organization_id: String,
    workspace: String,
    team_id: String,
    team_key: String,
}

impl Source {
    pub fn account(&self, scope: &Scope) -> Result<Account, Error> {
        if scope != &self.scope
            || scope.principal().as_str().starts_with("space:")
            || scope.project().as_str().starts_with("space:")
            || [
                &self.viewer_id,
                &self.team_id,
                &self.organization_id,
                &self.team_key,
                &self.workspace,
            ]
            .iter()
            .any(|s| {
                s.is_empty()
                    || !s
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            })
        {
            return Err(Error::AccessDenied);
        }
        Ok(Account {
            id: self.account.clone(),
            service: "linear".into(),
            label: format!(
                "{}/{} ({}/{})",
                self.workspace, self.team_key, self.organization_id, self.team_id
            ),
            self_identity: self.viewer_id.clone(),
            configuration: self.configuration.clone(),
            health: Health::Available,
        })
    }

    pub fn reviewed(&self, record: &CatalogRecord) -> Result<(), Error> {
        if !record
            .catalog
            .accounts
            .contains(&self.account(&record.scope)?)
        {
            return Err(Error::AccessDenied);
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Reply {
    viewer: Identity,
    team: Team,
}
#[derive(Deserialize)]
struct Identity {
    id: String,
}
#[derive(Deserialize)]
struct Organization {
    id: String,
    #[serde(rename = "urlKey")]
    workspace: String,
}
#[derive(Deserialize)]
struct Team {
    id: String,
    key: String,
    organization: Organization,
    issues: Issues,
}
#[derive(Deserialize)]
struct Issues {
    nodes: Vec<Issue>,
    #[serde(rename = "pageInfo")]
    page: Page,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    has_next_page: bool,
    end_cursor: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Issue {
    id: String,
    identifier: String,
    title: String,
    updated_at: String,
    url: String,
    team: Identity,
    state: State,
}
#[derive(Deserialize)]
struct State {
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sweep {
    pages: Vec<SourcePage<CompactRecord>>,
    inactive: BTreeMap<String, String>,
}

impl Sweep {
    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    pub fn inactive(&self) -> &BTreeMap<String, String> {
        &self.inactive
    }

    fn cursor(&self) -> Result<Option<String>, Error> {
        match self.pages.last().map(|p| &p.result) {
            None => Ok(None),
            Some(PageResult::Available {
                next: Some(cursor), ..
            }) => Ok(Some(cursor.clone())),
            _ => Err(Error::RevisionConflict),
        }
    }

    pub fn query(
        &self,
        source: &Source,
        catalog: &CatalogRecord,
        first: NonZeroU32,
    ) -> Result<Value, Error> {
        source.reviewed(catalog)?;
        Ok(
            json!({"query":QUERY, "variables":{"team":source.team_id, "first":first, "after":self.cursor()?}}),
        )
    }

    pub fn accept(
        &mut self,
        source: &Source,
        catalog: &CatalogRecord,
        first: NonZeroU32,
        response: (u16, &str),
        now: i64,
    ) -> Result<Option<Vec<CompactRecord>>, Error> {
        source.reviewed(catalog)?;
        if response.0 != 200 {
            return Err(Error::AccessDenied);
        }
        let mut envelope: Value = serde_json::from_str(response.1)?;
        if envelope
            .get("errors")
            .is_some_and(|errors| errors != &json!([]))
        {
            return Err(Error::InvalidRecord);
        }
        let Reply { viewer, team } =
            serde_json::from_value(envelope.get_mut("data").ok_or(Error::InvalidRecord)?.take())?;
        if viewer.id != source.viewer_id
            || team.id != source.team_id
            || team.key != source.team_key
            || team.organization.id != source.organization_id
            || team.organization.workspace != source.workspace
        {
            return Err(Error::AccessDenied);
        }
        let Issues { nodes, page } = team.issues;
        let after = self.cursor()?;
        if nodes.len() > first.get() as usize
            || nodes.is_empty() && (page.has_next_page || after.is_some())
        {
            return Err(Error::InvalidRecord);
        }
        let next = if page.has_next_page {
            Some(page.end_cursor.ok_or(Error::InvalidRecord)?)
        } else {
            None
        };
        let mut records = Vec::new();
        for issue in nodes {
            let link = format!(
                "https://linear.app/{}/issue/{}",
                source.workspace, issue.identifier
            );
            let number = issue
                .identifier
                .strip_prefix(&format!("{}-", team.key))
                .and_then(|n| n.parse::<NonZeroU32>().ok())
                .ok_or(Error::InvalidRecord)?;
            if issue.team.id != team.id
                || !issue
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
                || issue.identifier != format!("{}-{number}", team.key)
                || issue.title.trim().is_empty()
                || issue.url != link && !issue.url.starts_with(&format!("{link}/"))
            {
                return Err(Error::InvalidRecord);
            }
            match issue.state.kind.as_str() {
                "triage" | "backlog" | "unstarted" | "started" => (),
                "completed" | "canceled" | "duplicate" => {
                    self.inactive
                        .insert(issue.id.clone(), issue.state.kind.clone());
                }
                _ => return Err(Error::InvalidRecord),
            }
            records.push(CompactRecord {
                id: issue.id,
                summary: format!(
                    "{} [{}] {}",
                    issue.identifier, issue.state.kind, issue.title
                ),
                provenance: vec![link, issue.updated_at],
                omissions: vec!["description, comments and linked content".into()],
                detail: Detail::Unavailable {
                    reason: "Open the issue link to inspect details.".into(),
                },
            });
        }
        let last = next.is_none();
        if next.as_ref().is_some_and(|cursor| {
            after.as_ref() == Some(cursor)
                || self
                    .pages
                    .iter()
                    .any(|p| p.requested_cursor.as_ref() == Some(cursor))
        }) {
            return Err(Error::RevisionConflict);
        }
        let page = SourcePage {
            account: source.account.clone(),
            binding_revision: source.configuration.clone(),
            requested_cursor: after,
            observed_at_ms: now,
            result: PageResult::Available { records, next },
        };
        validate_compact_page(&catalog.catalog, &page)?;
        self.pages.push(page);
        if !last {
            return Ok(None);
        }
        let mut reader = SourceReader::new(source.account.clone(), source.configuration.clone());
        for page in &self.pages {
            validate_compact_page(&catalog.catalog, page)?;
            reader.accept(page.clone())?;
        }
        let (records, _) = reader.completed()?;
        let mut ids = BTreeSet::new();
        let mut urls = BTreeSet::new();
        if records
            .iter()
            .any(|r| !ids.insert(&r.id) || !urls.insert(&r.provenance[0]))
        {
            return Err(Error::RevisionConflict);
        }
        Ok(Some(records.to_vec()))
    }
}
