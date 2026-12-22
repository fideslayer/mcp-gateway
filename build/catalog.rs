#[path = "component_schemas.rs"]
mod component_schemas;
#[path = "operation.rs"]
mod operation;
#[path = "references.rs"]
mod references;
#[path = "schema.rs"]
mod schema;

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
    /// Operations this Gateway does not expose: operationId to the reason.
    #[serde(default)]
    hidden: std::collections::BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct Catalog {
    tools: Vec<operation::Tool>,
}

pub fn generate(manifest: &Path) -> Result<Catalog, String> {
    let services: Services = read(manifest)?;
    let parent = manifest.parent().ok_or("manifest has no parent")?;
    let mut tools = Vec::new();
    for service in services.services {
        let spec = parent.join(&service.spec_path);
        println!("cargo:rerun-if-changed={}", spec.display());
        let document = read(&spec)?;
        tools.extend(operation::parse(&document, &service)?);
    }
    tools.sort_by(|left, right| left.name.cmp(&right.name));
    if tools.windows(2).any(|pair| pair[0].name == pair[1].name) {
        return Err("duplicate generated MCP tool name".into());
    }
    Ok(Catalog { tools })
}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    serde_json::from_slice(&fs::read(path).map_err(|error| error.to_string())?)
        .map_err(|error| format!("{}: {error}", path.display()))
}
