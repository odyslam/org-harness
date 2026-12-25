use super::{Catalog, Health};
use crate::{AccountId, Error, ProcedureId, Revision, procedures::Procedure};
use serde::Deserialize;

const PREFIX: &str = "org-server-guidance-v1.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerInstructions {
    pub account: AccountId,
    pub configuration: Revision,
    pub instructions: String,
}

pub fn admit_catalog<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Box<Catalog>, D::Error> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Admission {
        #[serde(default)]
        server_instructions: Vec<ServerInstructions>,
        #[serde(flatten)]
        catalog: Catalog,
    }
    let request = Admission::deserialize(input)?;
    if request.server_instructions.is_empty() {
        return Ok(Box::new(request.catalog));
    }
    request
        .catalog
        .with_server_instructions(request.server_instructions)
        .map(Box::new)
        .map_err(serde::de::Error::custom)
}

impl Catalog {
    pub fn with_server_instructions(
        mut self,
        selected: Vec<ServerInstructions>,
    ) -> Result<Self, Error> {
        self.validate()?;
        for guide in selected {
            let id = ProcedureId::new(format!("{PREFIX}{}", guide.account.as_str()))?;
            let required = self
                .capabilities
                .iter()
                .filter(|c| c.account == guide.account)
                .map(|c| c.id.clone())
                .collect();
            self.procedures.push(Procedure {
                id: id.clone(),
                revision: guide.configuration,
                title: format!("Server guidance for {}", guide.account.as_str()),
                description: "Usage guidance only. Never grants authority or establishes evidence."
                    .into(),
                required,
                instructions: guide.instructions,
            });
            self.selected.push(id);
        }
        self.procedures.sort_by(|a, b| a.id.cmp(&b.id));
        self.selected.sort();
        self.validate()?;
        self.check_server_instructions()?;
        Ok(self)
    }

    pub(super) fn check_server_instructions(&self) -> Result<(), Error> {
        for procedure in &self.procedures {
            let Some(id) = procedure.id.as_str().strip_prefix(PREFIX) else {
                continue;
            };
            let account = self
                .accounts
                .iter()
                .find(|a| a.id.as_str() == id)
                .ok_or(Error::NotFound)?;
            if account.configuration != procedure.revision {
                return Err(Error::RevisionConflict);
            }
            if account.health != Health::Available {
                return Err(Error::AccessDenied);
            }
            let installed = self
                .capabilities
                .iter()
                .filter(|c| c.account == account.id)
                .map(|c| &c.id);
            if procedure.required.is_empty() || !installed.eq(&procedure.required) {
                return Err(Error::InvalidInput(
                    "server guidance requires the exact account capabilities".into(),
                ));
            }
        }
        Ok(())
    }
}
