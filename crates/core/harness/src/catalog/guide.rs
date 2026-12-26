use super::*;

const PREFIX: &str = "org-connection-guide-v1.";

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guide {
    pub title: String,
    pub description: String,
    pub instructions: String,
}

impl Guide {
    pub fn id(account: &AccountId) -> Result<ProcedureId, Error> {
        ProcedureId::new(format!("{PREFIX}{}", account.as_str()))
    }

    pub fn procedure(
        &self,
        catalog: &Catalog,
        account: &AccountId,
        required: Vec<CapabilityId>,
    ) -> Result<Procedure, Error> {
        let mut procedure = Procedure {
            id: Self::id(account)?,
            revision: Revision::new("draft")?,
            title: self.title.clone(),
            description: self.description.clone(),
            instructions: self.instructions.clone(),
            required,
        };
        procedure.validate(&catalog.available())?;
        procedure.revision = catalog.guide_revision(account, &procedure)?;
        Ok(procedure)
    }
}

impl Catalog {
    fn guide_revision(&self, id: &AccountId, procedure: &Procedure) -> Result<Revision, Error> {
        let account = self
            .accounts
            .iter()
            .find(|a| &a.id == id)
            .ok_or(Error::NotFound)?;
        if procedure.required.is_empty() {
            return Err(Error::InvalidRecord);
        }
        let tools = procedure
            .required
            .iter()
            .map(|required| {
                self.capabilities
                    .iter()
                    .find(|c| &c.id == required && &c.account == id)
                    .ok_or(Error::AccessDenied)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let content = serde_json::to_vec(&(
            id,
            &account.service,
            &account.label,
            &account.self_identity,
            &account.configuration,
            tools,
            &procedure.title,
            &procedure.description,
            &procedure.instructions,
        ))?;
        Revision::new(nanocode_digest::blake3(&content).to_hex().to_string())
    }

    pub(super) fn check_guide(&self, procedure: &Procedure) -> Result<(), Error> {
        if let Some(account) = procedure.id.as_str().strip_prefix(PREFIX)
            && self.guide_revision(&AccountId::new(account)?, procedure)? != procedure.revision
        {
            return Err(Error::RevisionConflict);
        }
        Ok(())
    }
}
