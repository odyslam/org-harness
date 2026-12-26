use super::host::HandHealth;
use org_harness_runtime::{
    Error,
    catalog::{CatalogRecord, Health},
};
use serde_json::{Value, json};
use std::num::NonZeroUsize;

pub(super) fn report(
    record: Option<&CatalogRecord>,
    hand: HandHealth,
    max_bytes: NonZeroUsize,
) -> Result<Value, Error> {
    let catalog = match record {
        None => json!({"status":"unconfigured"}),
        Some(record) => {
            let pin = record.pin()?;
            let accounts = record
                .catalog
                .accounts
                .iter()
                .map(|account| {
                    let status = match account.health {
                        Health::Available => "available",
                        Health::Unavailable { .. } => "unavailable",
                    };
                    json!({"id":account.id,"configuration":account.configuration,"status":status})
                })
                .collect::<Vec<_>>();
            let capabilities = record
                .catalog
                .capabilities
                .iter()
                .map(|capability| json!({"id":capability.id,"account":capability.account}))
                .collect::<Vec<_>>();
            json!({"status":"recorded","pin":pin,"accounts":accounts,"capabilities":capabilities,"available":record.catalog.available()})
        }
    };
    let value = json!({"catalog":catalog,"hand":hand});
    let required = serde_json::to_vec(&value)?.len();
    if required > max_bytes.get() {
        return Err(Error::BudgetExceeded {
            required,
            allowed: max_bytes.get(),
        });
    }
    Ok(value)
}
