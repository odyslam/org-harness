use super::*;
use std::collections::BTreeSet;

const ASSIGNED: &str = "query Assigned($repo:ID!,$first:Int!,$login:String!){viewer{id login} node(id:$repo){... on Repository{id nameWithOwner issues(first:$first,filterBy:{assignee:$login,states:[OPEN]},orderBy:{field:UPDATED_AT,direction:DESC}){totalCount pageInfo{hasNextPage endCursor} nodes{id number title state updatedAt url}}}}}";

pub struct Sample {
    pub records: Vec<CompactRecord>,
    pub titles: Vec<String>,
    pub total: usize,
}

impl Source {
    pub fn account(&self) -> &AccountId {
        &self.account
    }

    pub fn configuration(&self) -> &Revision {
        &self.configuration
    }

    pub fn sample_query(&self, first: NonZeroU32) -> Result<Value, Error> {
        if first.get() > 100 {
            return Err(Error::InvalidInput(
                "GitHub allows at most 100 issues per page".into(),
            ));
        }
        Ok(
            json!({"query":ASSIGNED,"variables":{"repo":self.repository_id,"first":first,"login":self.login}}),
        )
    }
}

impl Read {
    pub fn sample(&self, status: u16, body: &str, now: i64) -> Result<Sample, Error> {
        let Selection::Page { after: None, .. } = self.selection else {
            return Err(Error::AccessDenied);
        };
        let decoded = self
            .decode(status, body)
            .map_err(|(_, reason)| Error::InvalidInput(reason.into()))?;
        let page = SourcePage {
            account: self.source.account.clone(),
            binding_revision: self.source.configuration.clone(),
            requested_cursor: None,
            observed_at_ms: now,
            result: decoded.result,
        };
        validate_compact_page(&self.catalog, &page)?;
        let PageResult::Available { records, .. } = page.result else {
            return Err(Error::InvalidRecord);
        };
        if decoded.open.len() != records.len()
            || decoded.open.iter().collect::<BTreeSet<_>>().len() != records.len()
        {
            return Err(Error::InvalidRecord);
        }
        Ok(Sample {
            records,
            titles: decoded.titles,
            total: decoded.total.ok_or(Error::InvalidRecord)?,
        })
    }
}
