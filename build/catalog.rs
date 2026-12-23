#[path = "catalog_error.rs"]
mod catalog_error;
#[path = "component_schemas.rs"]
mod component_schemas;
#[path = "hidden_operations.rs"]
mod hidden_operations;
#[path = "hidden_operations_error.rs"]
mod hidden_operations_error;
#[path = "operation.rs"]
mod operation;
#[path = "output.rs"]
mod output;
#[path = "references.rs"]
mod references;
#[path = "schema.rs"]
mod schema;

pub use catalog_error::{CatalogError, Place};
pub use output::write_catalog;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct Services {
    services: Vec<Service>,
}

#[derive(Deserialize)]
pub(super) struct Service {
    pub id: String,
    spec_path: String,
    #[serde(default)]
    hidden: BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct Catalog {
    tools: Vec<operation::Tool>,
}

pub fn generate(manifest: &Path) -> Result<Catalog, CatalogError> {
    let services: Services = read(manifest)?;
    let parent = manifest.parent().unwrap_or(Path::new("."));
    let mut tools = Vec::new();
    // Maps each tool name to the place of the operation that produced it.
    let mut owners: HashMap<String, Place> = HashMap::new();
    for service in services.services {
        let spec = parent.join(&service.spec_path);
        println!("cargo:rerun-if-changed={}", spec.display());
        let document = read(&spec)?;
        let mut parsed =
            operation::parse(&document, &service).map_err(|source| CatalogError::Spec {
                file: spec.clone(),
                source: Box::new(source),
            })?;
        hidden_operations::remove(&service, &mut parsed)
            .map_err(|source| CatalogError::InvalidManifest(manifest.to_path_buf(), source))?;
        for tool in parsed {
            let place = Place {
                file: spec.clone(),
                method: tool.method.clone(),
                route: tool.path.clone(),
            };
            if let Some(first) = owners.get(&tool.name) {
                return Err(CatalogError::DuplicateToolName {
                    name: tool.name,
                    first: Box::new(first.clone()),
                    second: Box::new(place),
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
