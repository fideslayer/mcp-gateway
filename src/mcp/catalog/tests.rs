use serde_json::json;

use super::ToolCatalog;

#[test]
fn includes_only_explicit_metadata_and_hides_mutations_by_default() {
    let catalog = ToolCatalog::from_openapi(json!({
        "paths": { "/flows": {
            "get": { "summary": "List flows", "x-fideslayer-mcp": {
                "name": "list_flows", "readOnly": true
            }},
            "post": { "x-fideslayer-mcp": { "name": "create_flow" }},
            "delete": { "summary": "never exposed" }
        }}
    }))
    .unwrap();
    assert_eq!(catalog.list(false).len(), 1);
    assert_eq!(catalog.list(false)[0].name, "list_flows");
    assert_eq!(catalog.list(true).len(), 2);
}

#[test]
fn uses_openapi_request_body_and_path_parameter_schema() {
    let catalog = ToolCatalog::from_openapi(json!({
        "paths": { "/flows/{flow_id}": {
            "parameters": [{ "name": "flow_id", "required": true,
                "schema": { "type": "string" } }],
            "post": {
                "x-fideslayer-mcp": { "name": "update_flow" },
                "requestBody": { "content": { "application/json": { "schema": {
                    "type": "object", "required": ["name"],
                    "properties": { "name": { "type": "string" } }
                }}}}
            }
        }}
    }))
    .unwrap();
    let tool = catalog.get("update_flow", true).unwrap().tool();
    assert_eq!(tool.input_schema["properties"]["flow_id"]["type"], "string");
    assert_eq!(tool.input_schema["properties"]["name"]["type"], "string");
}

#[test]
fn rewrites_component_references_for_mcp_json_schema() {
    let catalog = ToolCatalog::from_openapi(json!({
        "components": { "schemas": { "Flow": {
            "type": "object", "properties": { "name": { "type": "string" } }
        }}},
        "paths": { "/flows": { "post": {
            "x-fideslayer-mcp": { "name": "create_flow" },
            "requestBody": { "content": { "application/json": { "schema": {
                "$ref": "#/components/schemas/Flow"
            }}}}
        }}}
    }))
    .unwrap();
    let tool = catalog.get("create_flow", true).unwrap().tool();
    assert_eq!(tool.input_schema["$ref"], "#/$defs/Flow");
    assert_eq!(
        tool.input_schema["$defs"]["Flow"]["properties"]["name"]["type"],
        "string"
    );
}
