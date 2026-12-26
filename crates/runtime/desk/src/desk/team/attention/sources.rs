use super::*;
use org_harness_runtime::evidence::linear;
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Selection {
    account: AccountId,
    pages: NonZeroU32,
    #[serde(default)]
    links: Vec<Link>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Link {
    github: String,
    linear: String,
}

impl Selection {
    pub(super) fn validate(&self, authority: &Authority<'_>) -> Result<()> {
        let source = authority.linear.ok_or(Error::AccessDenied)?;
        source.reviewed(&authority.record)?;
        if source.account != self.account {
            return Err(Error::AccessDenied.into());
        }
        let mut github = BTreeSet::new();
        let mut linear = BTreeSet::new();
        for link in &self.links {
            if link.github.trim().is_empty()
                || link.linear.trim().is_empty()
                || !github.insert(&link.github)
                || !linear.insert(&link.linear)
            {
                return Err(
                    Error::InvalidInput("Select distinct pairs of exact issue IDs".into()).into(),
                );
            }
        }
        Ok(())
    }
}

#[derive(Serialize)]
#[serde(untagged)]
pub(super) enum Cursor {
    Github(Sweep),
    Linear(LinearCursor),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinearCursor {
    github: Listing,
    linear: linear::Sweep,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Listing {
    pages: usize,
    records: Vec<CompactRecord>,
    open: BTreeSet<String>,
}

pub(super) enum Progress {
    More(Cursor),
    Complete(Snapshot),
    Incomplete(&'static str),
}

impl Cursor {
    pub(super) fn start() -> Self {
        Self::Github(Sweep::default())
    }

    pub(super) fn work(
        &self,
        authority: &Authority<'_>,
        grant: &Grant,
        attempt: &SessionId,
        deadline: i64,
    ) -> Result<Value> {
        let mut work = json!({"kind":"read","attempt":attempt,"deadline_ms":deadline,"sweep":self});
        let size = grant.policy.page_items;
        work["query"] = match self {
            Self::Github(sweep) => {
                sweep.query(authority.source, &authority.record, attempt.clone(), size)?
            }
            Self::Linear(LinearCursor { linear, .. }) => {
                work["provider"] = json!("linear");
                linear.query(
                    authority.linear.ok_or(Error::AccessDenied)?,
                    &authority.record,
                    size,
                )?
            }
        };
        Ok(work)
    }

    pub(super) fn accept(
        self,
        pass: &Pass<'_>,
        policy: &Policy,
        status: u16,
        body: &str,
    ) -> Result<Progress> {
        let authority = pass.authority;
        match self {
            Self::Github(mut sweep) => {
                let read = sweep.read(
                    authority.source,
                    &authority.record,
                    pass.attempt.clone(),
                    policy.page_items,
                )?;
                let Some(records) = sweep.accept(&read, status, body, pass.now)? else {
                    return Ok(if sweep.pages() >= policy.pages.get() as usize {
                        Progress::Incomplete("incomplete_page_budget")
                    } else {
                        Progress::More(Self::Github(sweep))
                    });
                };
                let open = records
                    .iter()
                    .filter(|r| sweep.is_open(&r.id))
                    .map(|r| r.id.clone())
                    .collect();
                let github = Listing {
                    pages: sweep.pages(),
                    records,
                    open,
                };
                if policy.linear.is_some() {
                    Ok(Progress::More(Self::Linear(LinearCursor {
                        github,
                        linear: linear::Sweep::default(),
                    })))
                } else {
                    Ok(Progress::Complete(Snapshot::github(github, pass.now)?))
                }
            }
            Self::Linear(LinearCursor { github, mut linear }) => {
                let selected = policy.linear.as_ref().ok_or(Error::AccessDenied)?;
                let source = authority.linear.ok_or(Error::AccessDenied)?;
                let Some(records) = linear.accept(
                    source,
                    &authority.record,
                    policy.page_items,
                    (status, body),
                    pass.now,
                )?
                else {
                    return Ok(if linear.pages() >= selected.pages.get() as usize {
                        Progress::Incomplete("incomplete_linear_page_budget")
                    } else {
                        Progress::More(Self::Linear(LinearCursor { github, linear }))
                    });
                };
                let mut snapshot = Snapshot::github(github, pass.now)?;
                snapshot.combine(selected, linear, records)?;
                Ok(Progress::Complete(snapshot))
            }
        }
    }
}

pub(super) struct Snapshot {
    pub coverage: Checkpoint,
    pub records: Vec<CompactRecord>,
    pub open: BTreeSet<String>,
    pub linked: BTreeMap<String, CompactRecord>,
    pub inactive: Vec<Value>,
}

impl Snapshot {
    fn github(github: Listing, now: i64) -> Result<Self> {
        let mut fingerprints = BTreeMap::new();
        for item in &github.records {
            fingerprints.insert(&item.id, digest(item)?);
        }
        let coverage = Checkpoint {
            at_ms: now,
            pages: github.pages,
            records: github.records.len(),
            digest: digest(&fingerprints)?,
            combined: None,
        };
        Ok(Self {
            coverage,
            records: github.records,
            open: github.open,
            linked: BTreeMap::new(),
            inactive: Vec::new(),
        })
    }

    fn combine(
        &mut self,
        selected: &Selection,
        sweep: linear::Sweep,
        records: Vec<CompactRecord>,
    ) -> Result<()> {
        let github = self.coverage.digest.clone();
        let mut counterparts = BTreeMap::new();
        let mut fingerprints = BTreeMap::new();
        let mut withheld = Vec::new();
        let mut linear: BTreeMap<_, _> = records.into_iter().map(|r| (r.id.clone(), r)).collect();
        let github_ids: BTreeSet<_> = self.records.iter().map(|r| r.id.clone()).collect();
        for (id, item) in &linear {
            fingerprints.insert(id.clone(), digest(item)?);
        }
        for pair in &selected.links {
            if !github_ids.contains(pair.github.as_str()) {
                return Err(Error::NotFound.into());
            }
            let mut peer = linear.remove(&pair.linear).ok_or(Error::NotFound)?;
            peer.id = format!("linear:{}:{}", selected.account.as_str(), pair.linear);
            let github_closed = !self.open.contains(&pair.github);
            let linear_state = sweep.inactive().get(&pair.linear);
            if github_closed || linear_state.is_some() {
                self.open.remove(&pair.github);
                withheld.push(json!({"github":pair.github,"linear":pair.linear,"github_closed":github_closed,"linear_inactive":linear_state}));
            }
            counterparts.insert(pair.github.clone(), peer);
        }
        for item in &self.records {
            if !self.open.contains(&item.id) && !counterparts.contains_key(&item.id) {
                self.inactive.push(
                    json!({"id":item.id,"summary":item.summary,"provenance":item.provenance}),
                );
            }
        }
        for (id, mut item) in linear {
            item.id = format!("linear:{}:{}", selected.account.as_str(), id);
            if github_ids.contains(item.id.as_str()) {
                return Err(Error::InvalidRecord.into());
            }
            if !sweep.inactive().contains_key(&id) {
                self.open.insert(item.id.clone());
            } else {
                self.inactive.push(
                    json!({"id":item.id,"summary":item.summary,"provenance":item.provenance}),
                );
            }
            self.records.push(item);
        }
        self.linked = counterparts;
        let linear_digest = digest(&fingerprints)?;
        let coverage = &mut self.coverage;
        coverage.combined = Some(json!({
            "github":{"pages":coverage.pages,"records":coverage.records,"digest":github},
            "linear":{"account":selected.account,"pages":sweep.pages(),"records":fingerprints.len(),"digest":linear_digest},
            "withheld":withheld
        }));
        coverage.pages += sweep.pages();
        coverage.records += fingerprints.len();
        coverage.digest = digest(&(github, linear_digest, &selected.account, &selected.links))?;
        Ok(())
    }
}
