#[path = "../build/catalog.rs"]
mod catalog;

use serde_json::{Value, json};
use std::fs;

const DEFAULT: &str = r#"{"services":[{"id":"registry","spec_path":"spec.json"}]}"#;
/// One broken input per line: `name | manifest | spec | fragments`; `D` is the default manifest.
const TABLE: &str = r##"
x_mcp_hide_not_boolean | D | {"paths":{"/items":{"get":{"operationId":"list","x-mcp-hide":"yes"}}}} | spec.json: ;; GET /items ;; x-mcp-hide must be a boolean
x_mcp_read_only_not_boolean | D | {"paths":{"/items":{"get":{"operationId":"list","x-mcp-read-only":1}}}} | spec.json: ;; GET /items ;; x-mcp-read-only must be a boolean
request_body_not_object | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":"json"}}}} | spec.json: ;; POST /items ;; requestBody must be an object
request_body_is_ref | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"$ref":"#/components/requestBodies/X"}}}}} | spec.json: ;; requestBody must be an object without $ref
request_body_without_json_schema | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"content":{"text/plain":{"schema":{}}}}}}}} | spec.json: ;; requestBody.content.application/json is required
request_body_required_not_boolean | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"required":"yes","content":{"application/json":{"schema":{}}}}}}}} | spec.json: ;; requestBody.required must be a boolean
parameter_not_object | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":["page"]}}}} | spec.json: ;; GET /items ;; parameter must be an object
parameter_header_location | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"header","name":"x","schema":{}}]}}}} | spec.json: ;; parameter.in must be `path` or `query`
path_level_parameter_without_operation | D | {"paths":{"/items":{"parameters":[{"in":"header","name":"x","schema":{}}]}}} | spec.json: ;; /items path-level parameters: parameter.in must be `path` or `query`
path_item_key_ref | D | {"paths":{"/items":{"$ref":"#/components/pathItems/X"}}} | spec.json: ;; /items: path item key $ref is not supported
path_item_key_wrong_case | D | {"paths":{"/items":{"GET":{"operationId":"list"}}}} | spec.json: ;; /items: path item key GET is not supported ;; parameters, summary, description, servers, or x-*
ref_outside_components_schemas | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"content":{"application/json":{"schema":{"$ref":"#/definitions/Thing"}}}}}}}} | spec.json: ;; $ref must be a string starting with `#/components/schemas/`
ref_not_string | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"content":{"application/json":{"schema":{"$ref":5}}}}}}}} | spec.json: ;; POST /items ;; $ref must be a string starting with
ref_sibling_replaces_key | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"content":{"application/json":{"schema":{"$ref":"#/components/schemas/Thing","properties":{}}}}}}}},"components":{"schemas":{"Thing":{"type":"object","properties":{"id":{"type":"string"}}}}}} | spec.json: ;; POST /items ;; properties must be absent or an annotation beside $ref
parameter_without_schema | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"query","name":"q"}]}}}} | spec.json: ;; parameter.schema is required
components_not_object | D | {"paths":{},"components":[]} | spec.json: ;; components must be an object
components_schemas_not_object | D | {"paths":{},"components":{"schemas":[]}} | spec.json: ;; components.schemas must be an object
paths_not_object | D | {"paths":[]} | spec.json: ;; paths must be an object
parameter_required_not_boolean | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"query","name":"q","required":"yes","schema":{}}]}}}} | spec.json: ;; parameter.required of q must be a boolean
parameter_name_not_string | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"query","name":5,"schema":{}}]}}}} | spec.json: ;; GET /items ;; parameter.name must be a non-empty string
duplicate_parameter_in_one_list | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"query","name":"q","schema":{}},{"in":"query","name":"q","schema":{}}]}}}} | spec.json: ;; GET /items ;; query q is listed twice in one list
summary_not_string | D | {"paths":{"/items":{"get":{"operationId":"list","summary":5}}}} | spec.json: ;; GET /items ;; summary must be a string
description_not_string | D | {"paths":{"/items":{"get":{"operationId":"list","description":5}}}} | spec.json: ;; GET /items ;; description must be a string
operation_not_object | D | {"paths":{"/items":{"get":"list"}}} | spec.json: ;; GET /items ;; operation must be an object
parameter_is_ref | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"$ref":"#/components/parameters/Q"}]}}}} | spec.json: ;; parameter must be an object without $ref
component_schema_not_object | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"content":{"application/json":{"schema":{"$ref":"#/components/schemas/Thing"}}}}}}},"components":{"schemas":{"Thing":true}}} | spec.json: ;; components.schemas.Thing must be an object
parameter_description_not_string | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"query","name":"q","description":5,"schema":{}}]}}}} | spec.json: ;; parameter.description of q must be a string
hidden_name_not_exposed | {"services":[{"id":"registry","spec_path":"spec.json","hidden":{"nope":"internal"}}]} | {"paths":{"/items":{"get":{"operationId":"list"}}}} | services.json: ;; service registry hides nope, which is not an exposed operation
hidden_reason_empty | {"services":[{"id":"registry","spec_path":"spec.json","hidden":{"list":" "}}]} | {"paths":{"/items":{"get":{"operationId":"list"}}}} | services.json: ;; service registry hides list with an empty reason
services_empty | {"services":[]} | {"paths":{}} | services.json: ;; services must be a list with at least one service
service_id_empty | {"services":[{"id":"","spec_path":"spec.json"}]} | {"paths":{}} | services.json: ;; id must be a non-empty string
manifest_unknown_field | {"services":[{"id":"registry","spec_path":"spec.json","extra":1}]} | {"paths":{}} | services.json: ;; unknown field `extra`
path_item_key_x_mcp | D | {"paths":{"/items":{"x-mcp-hide":true,"get":{"operationId":"list"}}}} | spec.json: ;; /items: path item key x-mcp-hide is not supported
hidden_duplicate_operation_id | {"services":[{"id":"registry","spec_path":"spec.json","hidden":{"list":"internal"}}]} | {"paths":{"/a":{"get":{"operationId":"list"}},"/b":{"get":{"operationId":"list"}}}} | duplicate generated MCP tool name: registry__list
"##;

/// Builds the catalog for one manifest and spec in a scratch directory; returns the catalog or the error text.
fn build(name: &str, manifest: &str, spec: &str) -> Result<Value, String> {
    let dir = std::env::temp_dir().join(format!("catalog-input-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).expect("temporary directory is created");
    fs::write(dir.join("services.json"), manifest).expect("test file is written");
    fs::write(dir.join("spec.json"), spec).expect("test file is written");
    let built = catalog::write_catalog(&dir.join("services.json"), Ok(dir.clone()));
    let output = built.map_err(|error| error.to_string()).and_then(|()| {
        let bytes = fs::read(dir.join("tool_catalog.json")).map_err(|error| error.to_string())?;
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())
    });
    fs::remove_dir_all(&dir).expect("scratch directory is removed");
    output
}

#[test]
fn broken_inputs_name_file_place_field_and_fix() {
    for row in TABLE.lines().filter(|line| !line.trim().is_empty()) {
        let cells: Vec<&str> = row.split(" | ").collect();
        let &[name, manifest, spec, fragments] = cells.as_slice() else {
            panic!("row needs four cells: {row}");
        };
        let manifest = if manifest == "D" { DEFAULT } else { manifest };
        let error = build(name, manifest, spec).expect_err(name);
        for fragment in fragments.split(" ;; ") {
            assert!(error.contains(fragment), "{name}: {fragment:?}\n{error}");
        }
    }
}

const VALID_MANIFEST: &str = r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"remove":"internal only"}}]}"#;
const VALID_SPEC: &str = r#"{"paths":{"/items":{
  "parameters":[{"in":"query","name":"page","required":true,"description":"Page number","schema":{"type":"integer"}}],
  "get":{"operationId":"list","parameters":[{"in":"query","name":"page","required":false,"description":"Page number","schema":{"type":"integer","description":"Schema text"}}]},
  "post":{"operationId":"create","requestBody":{"required":true,"content":{"application/json":{"schema":{"type":"object","properties":{"$ref":{"type":"string"}}}}}}},
  "delete":{"operationId":"remove"}}}}"#;

#[test]
fn valid_hidden_name_removes_only_its_tool_and_path_query_parameter_appears() {
    let output = build("valid", VALID_MANIFEST, VALID_SPEC).expect("valid catalog builds");
    assert_eq!(output["tools"].as_array().map(Vec::len), Some(2));
    assert_eq!(output["tools"][0]["name"], "registry__create");
    assert_eq!(output["tools"][1]["name"], "registry__list");
    let create = &output["tools"][0]["input_schema"];
    let list = &output["tools"][1]["input_schema"];
    let query = &list["properties"]["query"];
    assert_eq!(query["properties"]["page"]["description"], "Page number");
    // The list operation overrides the path-level page parameter as optional, so it is not required.
    assert!(query.get("required").is_none());
    assert_eq!(create["properties"]["query"]["required"], json!(["page"]));
    let body = &create["properties"]["body"]["properties"];
    assert_eq!(body["$ref"]["type"], "string");
}
