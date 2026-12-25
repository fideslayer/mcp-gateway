//! Output payload schemas: owning-service success responses plus Gateway-owned results.
use std::{collections::BTreeMap, fs, path::Path};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

type Collected = (BTreeMap<String, String>, BTreeMap<String, Value>, Sha256);

pub(super) fn collect(root: &Path) -> Result<Collected, Box<dyn std::error::Error>> {
    let manifest_bytes = fs::read(root.join("openapi/services.json"))?;
    let manifest: Value = serde_json::from_slice(&manifest_bytes)?;
    let services = manifest["services"]
        .as_array()
        .ok_or("services must be an array")?;
    let mut urls = BTreeMap::new();
    let mut outputs = BTreeMap::new();
    let mut upstream_hash = Sha256::new();
    upstream_hash.update(&manifest_bytes);
    for service in services {
        let id = service["id"].as_str().ok_or("service id missing")?;
        // Only catalog loading needs a base URL; it is never contacted or exported.
        urls.insert(id.to_owned(), "http://127.0.0.1:1".to_owned());
        let bytes = fs::read(
            root.join("openapi")
                .join(service["spec_path"].as_str().ok_or("spec path missing")?),
        )?;
        upstream_hash.update(&bytes);
        let document: Value = serde_json::from_slice(&bytes)?;
        for item in document["paths"]
            .as_object()
            .ok_or("paths missing")?
            .values()
        {
            for (method, operation) in item.as_object().ok_or("path item invalid")? {
                if !["get", "put", "post", "delete", "patch"].contains(&method.as_str()) {
                    continue;
                }
                if operation["x-mcp-hide"] == true {
                    continue;
                }
                let Some(operation_id) = operation["operationId"].as_str() else {
                    continue;
                };
                let name = format!("{id}__{operation_id}");
                let mut variants = Vec::new();
                for (status, response) in operation["responses"]
                    .as_object()
                    .ok_or("responses missing")?
                {
                    if !status.starts_with('2') {
                        continue;
                    }
                    // Gateway parses 2xx bodies as JSON where the status declares JSON: an empty or non-JSON body is an error; other statuses stay null.
                    if name == "registry__artifact" {
                        // Artifact bytes may themselves be JSON. Gateway attempts JSON decoding
                        // regardless of Content-Type; OpenAPI supplies no payload contract here.
                        variants.push(json!({}));
                    } else if let Some(schema) =
                        response.pointer("/content/application~1json/schema")
                    {
                        variants.push(schema.clone());
                    } else {
                        variants.push(json!({"type": "null"}));
                    }
                }
                if variants.is_empty() {
                    return Err(format!("No success contract for {name}").into());
                }
                let payload = if variants.len() == 1 {
                    variants.remove(0)
                } else {
                    json!({"anyOf": variants})
                };
                let payload = if name == "registry__list_flows" {
                    let wrapped =
                        crate::mcp::call_owning_service::create_discovery_catalog_result::output_schema(
                            payload.clone(),
                        );
                    json!({"anyOf": [payload, wrapped]})
                } else {
                    payload
                };
                let mut schema = payload.as_object().ok_or("schema must be object")?.clone();
                schema.insert(
                    "$schema".into(),
                    json!("https://json-schema.org/draft/2020-12/schema"),
                );
                schema.insert("components".into(), document["components"].clone());
                outputs.insert(name, Value::Object(schema));
            }
        }
    }
    outputs.insert(
        "fideslayer_list_workspaces".to_owned(),
        serde_json::to_value(schemars::schema_for!(
            crate::mcp::custom_tools::list_workspaces_service::WorkspaceList
        ))?,
    );
    Ok((urls, outputs, upstream_hash))
}
