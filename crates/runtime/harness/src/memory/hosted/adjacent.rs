use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Source {
    pub adjacent: Option<Side>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Side {
    Before,
    After,
}

impl Side {
    pub async fn read(
        self,
        sql: Arc<dyn Sql + Send + Sync>,
        binding: &SessionBinding,
        source: &Page,
        policy: &Policy,
        state_bytes: NonZeroUsize,
        projection: &dyn export::TextProjection,
    ) -> Result<Page, Error> {
        let allowed = policy.adjacent_gates.ok_or(Error::AccessDenied)?;
        let available = match self {
            Self::Before => source.after,
            Self::After => source
                .available
                .checked_sub(source.through)
                .ok_or(Error::InvalidRecord)?,
        };
        let count = u32::try_from(available.min(u64::from(allowed.get())))
            .ok()
            .and_then(NonZeroU32::new)
            .ok_or(Error::NotFound)?;
        let (after, window) = match self {
            Self::Before => (
                source.after - u64::from(count.get()),
                Window::LastTurn(count),
            ),
            Self::After => (source.through, Window::FirstTurn(count)),
        };
        let mut page = reviewed_page(
            sql,
            binding,
            after,
            window,
            NonZeroUsize::new(policy.page_bytes.get() as usize).ok_or(Error::InvalidRecord)?,
            state_bytes,
            projection,
        )
        .await?;
        if !page.reviewable()
            || page.available < source.available
            || !page
                .entries
                .iter()
                .any(|entry| entry.content.human().is_some())
        {
            return Err(invalid(
                "no complete verified adjacent turn in the admitted window",
            ));
        }
        page.available = source.available;
        Ok(page)
    }
}

pub(super) fn digest(page: &Page) -> Result<nanocode_gatelog::Hash, Error> {
    Ok(nanocode_gatelog::hash(&serde_json::to_vec(page)?))
}
