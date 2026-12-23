use super::{CatalogError, generate};
use std::env::VarError;
use std::fs;
use std::path::{Path, PathBuf};

pub fn write_catalog(manifest: &Path, out: Result<PathBuf, VarError>) -> Result<(), CatalogError> {
    write_output(manifest, out).map_err(|source| CatalogError::Build {
        source: source.into(),
    })
}

fn write_output(manifest: &Path, out_dir: Result<PathBuf, VarError>) -> Result<(), CatalogError> {
    let out_dir = out_dir.map_err(|source| CatalogError::MissingOutDir { source })?;
    let catalog = generate(manifest)?;
    let output = out_dir.join("tool_catalog.json");
    let bytes =
        serde_json::to_vec(&catalog).map_err(|source| CatalogError::Serialize { source })?;
    fs::write(&output, bytes).map_err(|source| CatalogError::WriteCatalog {
        path: output,
        source,
    })
}
