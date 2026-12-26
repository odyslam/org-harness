use super::*;
use std::collections::BTreeSet;

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sweep {
    total: Option<usize>,
    open: BTreeSet<String>,
    pages: Vec<SourcePage<CompactRecord>>,
}

impl Sweep {
    pub fn is_open(&self, id: &str) -> bool {
        self.open.contains(id)
    }

    pub fn query(
        &self,
        source: &Source,
        record: &CatalogRecord,
        session: crate::SessionId,
        first: NonZeroU32,
    ) -> Result<Value, Error> {
        Ok(self.read(source, record, session, first)?.query())
    }

    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    fn cursor(&self) -> Result<Option<String>, Error> {
        match self.pages.last().map(|page| &page.result) {
            None => Ok(None),
            Some(PageResult::Available {
                next: Some(cursor), ..
            }) => Ok(Some(cursor.clone())),
            _ => Err(Error::InvalidRecord),
        }
    }

    pub fn accept(
        &mut self,
        read: &Read,
        status: u16,
        body: &str,
        now: i64,
    ) -> Result<Option<Vec<CompactRecord>>, Error> {
        let Selection::Page { after, .. } = &read.selection else {
            return Err(Error::AccessDenied);
        };
        if *after != self.cursor()? {
            return Err(Error::RevisionConflict);
        }
        let response::Decoded {
            result,
            total: count,
            open,
            ..
        } = read
            .decode(status, body)
            .map_err(|(_, reason)| Error::InvalidInput(reason.into()))?;
        let total = count.ok_or(Error::InvalidRecord)?;
        if self.total.is_some_and(|prior| prior != total) {
            return Err(Error::RevisionConflict);
        }
        self.total = Some(total);
        self.open.extend(open);
        let page = SourcePage {
            account: read.source.account.clone(),
            binding_revision: read.source.configuration.clone(),
            requested_cursor: after.clone(),
            observed_at_ms: now,
            result,
        };
        validate_compact_page(&read.catalog, &page)?;
        let complete = matches!(page.result, PageResult::Available { next: None, .. });
        if let PageResult::Available {
            next: Some(next), ..
        } = &page.result
            && self
                .pages
                .iter()
                .any(|p| p.requested_cursor.as_ref() == Some(next))
        {
            return Err(Error::RevisionConflict);
        }
        self.pages.push(page);
        if !complete {
            return Ok(None);
        }
        let mut reader = SourceReader::new(
            read.source.account.clone(),
            read.source.configuration.clone(),
        );
        for page in &self.pages {
            validate_compact_page(&read.catalog, page)?;
            reader.accept(page.clone())?;
        }
        let (records, _) = reader.completed()?;
        let mut ids = BTreeSet::new();
        let mut urls = BTreeSet::new();
        if records.len() != total
            || records
                .iter()
                .any(|r| !ids.insert(&r.id) || !urls.insert(&r.provenance[0]))
        {
            return Err(Error::RevisionConflict);
        }
        Ok(Some(records.to_vec()))
    }

    pub fn read(
        &self,
        source: &Source,
        record: &CatalogRecord,
        session: crate::SessionId,
        first: NonZeroU32,
    ) -> Result<Read, Error> {
        if first.get() > 100 {
            return Err(Error::InvalidInput(
                "GitHub allows at most 100 issues per page".into(),
            ));
        }
        Ok(Read {
            session,
            source: source.clone(),
            catalog: source.reviewed(record)?,
            selection: Selection::Page {
                first,
                after: self.cursor()?,
            },
        })
    }
}
