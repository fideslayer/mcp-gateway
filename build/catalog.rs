#[path = "catalog_error.rs"]
mod catalog_error;
#[path = "component_schemas.rs"]
mod component_schemas;
#[path = "operation.rs"]
mod operation;
#[path = "references.rs"]
mod references;
#[path = "schema.rs"]
mod schema;

pub use catalog_error::CatalogError;

use std::{collections::HashMap, fs, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Services {
    services: Vec<Service>,
}

#[derive(Deserialize)]
pub(super) struct Service {
    pub id: String,
    spec_path: String,
}

#[derive(Serialize)]
pub struct Catalog {
    tools: Vec<operation::Tool>,
}

pub fn generate(manifest: &Path) -> Result<Catalog, CatalogError> {
    let services: Services = read(manifest)?;
    let parent = manifest
        .parent()
        .ok_or_else(|| CatalogError::ManifestWithoutParent {
            manifest: manifest.to_path_buf(),
        })?;
    let mut tools = Vec::new();
    // Maps each tool name to "spec-path METHOD /route" of the operation that produced it.
    let mut owners: HashMap<String, String> = HashMap::new();
    for service in services.services {
        let spec = parent.join(&service.spec_path);
        println!("cargo:rerun-if-changed={}", spec.display());
        let document = read(&spec)?;
        let parsed =
            operation::parse(&document, &service).map_err(|source| CatalogError::Spec {
                file: spec.clone(),
                source: Box::new(source),
            })?;
        for tool in parsed {
            let place = format!("{} {} {}", spec.display(), tool.method, tool.path);
            if let Some(first) = owners.get(&tool.name) {
                return Err(CatalogError::DuplicateToolName {
                    name: tool.name,
                    first: first.clone(),
                    second: place,
                });
            }
            owners.insert(tool.name.clone(), place);
            tools.push(tool);
        }
    }
    tools.sort_by(|left, right| left.name.cmp(&right.name));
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
