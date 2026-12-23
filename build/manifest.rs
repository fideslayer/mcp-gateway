use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::{CatalogError, Service, input_shape::read, input_shape::wrong, operation::Tool};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    services: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    spec_path: String,
    #[serde(default)]
    hidden: BTreeMap<String, String>,
}

/// One manifest service and the operations it hides from MCP, by operationId and reason.
pub(super) struct ServiceEntry {
    pub(super) service: Service,
    hidden: BTreeMap<String, String>,
}

pub(super) fn load(path: &Path) -> Result<Vec<ServiceEntry>, CatalogError> {
    let manifest: Manifest = read(path)?;
    if manifest.services.is_empty() {
        let source = wrong("services", "a list with at least one service");
        return Err(in_file(path, source));
    }
    manifest
        .services
        .into_iter()
        .map(|entry| entry_of(path, entry))
        .collect()
}

fn entry_of(path: &Path, entry: Entry) -> Result<ServiceEntry, CatalogError> {
    if entry.id.is_empty() {
        return Err(in_file(path, wrong("id", "a non-empty string")));
    }
    for (name, reason) in &entry.hidden {
        if reason.trim().is_empty() {
            let field = format!("hidden.{name}");
            return Err(in_file(path, wrong(&field, "a non-empty reason")));
        }
    }
    Ok(ServiceEntry {
        service: Service {
            id: entry.id,
            spec_path: entry.spec_path,
        },
        hidden: entry.hidden,
    })
}

impl ServiceEntry {
    /// Drops the hidden operations; a hidden name the spec does not expose is an error.
    pub(super) fn visible(
        &self,
        tools: Vec<Tool>,
        manifest: &Path,
    ) -> Result<Vec<Tool>, CatalogError> {
        let hidden: Vec<String> = self
            .hidden
            .keys()
            .map(|name| format!("{}__{name}", self.service.id))
            .collect();
        for (name, full) in self.hidden.keys().zip(&hidden) {
            if !tools.iter().any(|tool| &tool.name == full) {
                let field = format!("hidden.{name}");
                let source = wrong(&field, "an operationId the spec exposes");
                return Err(in_file(manifest, source));
            }
        }
        Ok(tools
            .into_iter()
            .filter(|tool| !hidden.contains(&tool.name))
            .collect())
    }
}

fn in_file(file: &Path, source: CatalogError) -> CatalogError {
    CatalogError::InFile {
        file: file.into(),
        source: Box::new(source),
    }
}
