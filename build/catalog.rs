#[path = "catalog_error.rs"]
mod catalog_error;
#[path = "catalog_place.rs"]
mod catalog_place;
#[path = "component_schemas.rs"]
mod component_schemas;
#[path = "contract_json_reply.rs"]
mod contract_json_reply;
#[path = "input_shape.rs"]
mod input_shape;
#[path = "operation.rs"]
mod operation;
#[path = "references.rs"]
mod references;
#[path = "schema.rs"]
mod schema;
#[path = "service_manifest.rs"]
mod service_manifest;
#[path = "service_manifest_error.rs"]
mod service_manifest_error;
pub use {catalog_error::CatalogError, catalog_place::Place};

use std::collections::HashMap;
use std::env::VarError;
use std::fs;
use std::io::ErrorKind::{NotADirectory as NotDir, NotFound};
use std::path::{Path, PathBuf};

use serde::Serialize;
use service_manifest::{Service, Services};

#[derive(Serialize)]
pub struct Catalog {
    tools: Vec<operation::Tool>,
}

pub fn generate(manifest: &Path) -> Result<Catalog, CatalogError> {
    let services: Services = input_shape::read(manifest)?;
    service_manifest::check_services(manifest, &services)?;
    let parent = manifest.parent().unwrap_or(Path::new("."));
    let mut tools = Vec::new();
    // Maps each tool name to the place of the operation that produced it.
    let mut owners: HashMap<String, Place> = HashMap::new();
    for service in services.services {
        let spec = parent.join(&service.spec_path);
        println!("cargo:rerun-if-changed={}", spec.display());
        let document = input_shape::read(&spec)?;
        let parsed =
            operation::parse(&document, &service).map_err(|source| CatalogError::InFile {
                file: spec.clone(),
                source: Box::new(source),
            })?;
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
        // After the loop, so a duplicated name fails as DuplicateToolName first.
        service_manifest::apply_hidden(&service, &mut tools)
            .map_err(|source| CatalogError::InvalidManifest(manifest.to_path_buf(), source))?;
    }
    tools.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(Catalog { tools })
}

pub fn write_catalog(manifest: &Path, out: Result<PathBuf, VarError>) -> Result<(), CatalogError> {
    write_output(manifest, out).map_err(|source| CatalogError::Build {
        source: source.into(),
    })
}

fn write_output(manifest: &Path, out_dir: Result<PathBuf, VarError>) -> Result<(), CatalogError> {
    let out_dir = out_dir.map_err(|source| CatalogError::MissingOutDir { source })?;
    let output = out_dir.join("tool_catalog.json");
    if !out_dir.is_dir() {
        let kind = if out_dir.exists() { NotDir } else { NotFound };
        return Err(CatalogError::WriteCatalog {
            path: output,
            source: kind.into(),
        });
    }
    let catalog = generate(manifest)?;
    let bytes =
        serde_json::to_vec(&catalog).map_err(|source| CatalogError::Serialize { source })?;
    fs::write(&output, bytes).map_err(|source| CatalogError::WriteCatalog {
        path: output,
        source,
    })
}
