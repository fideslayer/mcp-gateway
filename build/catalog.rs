#[path = "catalog_error.rs"]
mod catalog_error;
#[path = "component_schemas.rs"]
mod component_schemas;
#[path = "input_shape.rs"]
mod input_shape;
#[path = "manifest.rs"]
mod manifest;
#[path = "operation.rs"]
mod operation;
#[path = "references.rs"]
mod references;
#[path = "schema.rs"]
mod schema;

pub use catalog_error::{CatalogError, Place};

use std::collections::HashMap;
use std::env::VarError;
use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::Serialize;

pub(super) struct Service {
    pub id: String,
    spec_path: String,
}

#[derive(Serialize)]
pub struct Catalog {
    tools: Vec<operation::Tool>,
}

pub fn generate(manifest: &Path) -> Result<Catalog, CatalogError> {
    let entries = manifest::load(manifest)?;
    let parent = manifest.parent().unwrap_or(Path::new("."));
    let mut tools = Vec::new();
    // Maps each tool name to the place of the operation that produced it.
    let mut owners: HashMap<String, Place> = HashMap::new();
    for entry in &entries {
        let spec = parent.join(&entry.service.spec_path);
        println!("cargo:rerun-if-changed={}", spec.display());
        let document = input_shape::read(&spec)?;
        let parsed =
            operation::parse(&document, &entry.service).map_err(|source| CatalogError::InFile {
                file: spec.clone(),
                source: Box::new(source),
            })?;
        for tool in &parsed {
            let place = Place {
                file: spec.clone(),
                method: tool.method.clone(),
                route: tool.path.clone(),
            };
            if let Some(first) = owners.get(&tool.name) {
                return Err(CatalogError::DuplicateToolName {
                    name: tool.name.clone(),
                    first: Box::new(first.clone()),
                    second: Box::new(place),
                });
            }
            owners.insert(tool.name.clone(), place);
        }
        tools.extend(entry.visible(parsed, manifest)?);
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
    // Checked before the inputs, so a missing output directory is reported first.
    if !out_dir.is_dir() {
        let kind = if out_dir.exists() {
            io::ErrorKind::NotADirectory
        } else {
            io::ErrorKind::NotFound
        };
        let source = io::Error::from(kind);
        return Err(CatalogError::WriteCatalog {
            path: output,
            source,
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
