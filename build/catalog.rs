#[path = "component_schemas.rs"]
mod component_schemas;
#[path = "operation.rs"]
mod operation;
#[path = "references.rs"]
mod references;
#[path = "schema.rs"]
mod schema;

use std::path::PathBuf;
use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Every way the catalog build can fail.
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("{}: {source}", path.display())]
    ReadFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{}: {source}", path.display())]
    ParseJson {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("manifest has no parent")]
    ManifestWithoutParent,
    #[error("duplicate generated MCP tool name: {name}")]
    DuplicateToolName { name: String },
    #[error("OpenAPI document has no paths object")]
    MissingPaths,
    #[error("path item must be an object: {path}")]
    PathItemNotObject { path: String },
    #[error("operationId must be a non-empty string: {method} {path}")]
    MissingOperationId { path: String, method: String },
    #[error("parameters must be an array: {location}")]
    ParametersNotArray { location: String },
    #[error("parameter name is required: {location}")]
    ParameterNameMissing { location: String },
    #[error("recursive schema reference: {name}")]
    RecursiveSchema { name: String },
    #[error("unknown schema reference: {name}")]
    UnknownSchema { name: String },
}

#[derive(Deserialize)]
struct Services {
    services: Vec<Service>,
}

#[derive(Deserialize)]
pub(super) struct Service {
    pub id: String,
    spec_path: String,
    /// Operations this Gateway does not expose: operationId to the reason.
    #[serde(default)]
    hidden: std::collections::BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct Catalog {
    tools: Vec<operation::Tool>,
}

pub fn generate(manifest: &Path) -> Result<Catalog, CatalogError> {
    let services: Services = read(manifest)?;
    let parent = manifest
        .parent()
        .ok_or(CatalogError::ManifestWithoutParent)?;
    let mut tools = Vec::new();
    for service in services.services {
        let spec = parent.join(&service.spec_path);
        println!("cargo:rerun-if-changed={}", spec.display());
        let document = read(&spec)?;
        tools.extend(operation::parse(&document, &service)?);
    }
    tools.sort_by(|left, right| left.name.cmp(&right.name));
    if let Some(pair) = tools.windows(2).find(|pair| pair[0].name == pair[1].name) {
        return Err(CatalogError::DuplicateToolName {
            name: pair[0].name.clone(),
        });
    }
    Ok(Catalog { tools })
}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, CatalogError> {
    let bytes = fs::read(path).map_err(|source| CatalogError::ReadFile {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|source| CatalogError::ParseJson {
        path: path.to_path_buf(),
        source,
    })
}
