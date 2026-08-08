use serde_json::json;

use crate::config::OpenApiService;

use super::openapi;

fn service(id: &str) -> OpenApiService {
    OpenApiService {
        id: id.into(),
        spec_url: Some("http://spec.invalid/openapi.json".into()),
        spec_path: None,
        base_url: format!("http://{id}.internal"),
    }
}

#[test]
fn namespaces_independent_specs_and_hides_mutations() {
    let inventory = openapi::parse(json!({ "paths": { "/items": { "get": { "summary": "List items", "x-mcp": { "name": "list" } } } } }), &service("inventory")).unwrap();
    let billing = openapi::parse(json!({ "paths": { "/invoices": { "post": { "x-mcp": { "name": "create", "readOnly": false } } } } }), &service("billing")).unwrap();
    assert_eq!(inventory[0].name, "inventory__list");
    assert_eq!(billing[0].name, "billing__create");
    assert!(inventory[0].read_only);
    assert!(!billing[0].read_only);
}

#[test]
fn creates_separate_path_query_and_body_inputs() {
    let tools = openapi::parse(json!({ "paths": { "/items/{id}": { "parameters": [{ "in": "path", "name": "id", "required": true, "schema": { "type": "string" } }], "patch": { "x-mcp": { "name": "update" }, "parameters": [{ "in": "query", "name": "dry_run", "schema": { "type": "boolean" } }], "requestBody": { "required": true, "content": { "application/json": { "schema": { "type": "object", "properties": { "label": { "type": "string" } } } } } } } } } }), &service("inventory")).unwrap();
    let input = tools[0].tool().input_schema;
    assert_eq!(
        input["properties"]["path"]["properties"]["id"]["type"],
        "string"
    );
    assert_eq!(
        input["properties"]["query"]["properties"]["dry_run"]["type"],
        "boolean"
    );
    assert_eq!(
        input["properties"]["body"]["properties"]["label"]["type"],
        "string"
    );
}

#[test]
fn ignores_operations_without_explicit_opt_in() {
    let tools = openapi::parse(
        json!({ "paths": { "/items": { "get": { "operationId": "not_exposed" } } } }),
        &service("inventory"),
    )
    .unwrap();
    assert!(tools.is_empty());
}
