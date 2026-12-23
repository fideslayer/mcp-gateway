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

use std::{fs, path::Path};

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
    for service in services.services {
        let spec = parent.join(&service.spec_path);
        println!("cargo:rerun-if-changed={}", spec.display());
        let document = read(&spec)?;
        let parsed =
            operation::parse(&document, &service).map_err(|source| CatalogError::Spec {
                file: spec,
                source: Box::new(source),
            })?;
        tools.extend(parsed);
    }
    tools.sort_by(|left, right| left.name.cmp(&right.name));
    if let Some(pair) = tools.windows(2).find(|pair| pair[0].name == pair[1].name) {
        return Err(CatalogError::DuplicateToolName {
            manifest: manifest.to_path_buf(),
            name: pair[0].name.clone(),
            first: format!("{} {}", pair[0].method, pair[0].path),
            second: format!("{} {}", pair[1].method, pair[1].path),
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
