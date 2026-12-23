#[path = "../build/catalog.rs"]
mod catalog;

use std::{fs, path::PathBuf};

use serde_json::Value;

const DEFAULT: &str = r#"{"services":[{"id":"registry","spec_path":"spec.json"}]}"#;

/// One broken input per line: `name | manifest | spec | fragments`.
/// `D` means the default manifest; fragments are separated by ` ;; `.
const TABLE: &str = r##"
x_mcp_hide_not_boolean | D | {"paths":{"/items":{"get":{"operationId":"list","x-mcp-hide":"yes"}}}} | GET /items ;; x-mcp-hide must be a boolean
x_mcp_read_only_not_boolean | D | {"paths":{"/items":{"get":{"operationId":"list","x-mcp-read-only":1}}}} | GET /items ;; x-mcp-read-only must be a boolean
request_body_not_object | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":"json"}}}} | POST /items ;; requestBody must be an object
request_body_is_ref | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"$ref":"#/components/requestBodies/X"}}}}} | requestBody must be an object without $ref
request_body_without_json_schema | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"content":{"text/plain":{"schema":{}}}}}}}} | requestBody.content.application/json is required
request_body_required_not_boolean | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"required":"yes","content":{"application/json":{"schema":{}}}}}}}} | required must be a boolean
parameter_not_object | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":["page"]}}}} | GET /items ;; parameter must be an object
parameter_header_location | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"header","name":"x","schema":{}}]}}}} | parameter.in must be `path` or `query`
path_level_parameter_without_operation | D | {"paths":{"/items":{"parameters":[{"in":"header","name":"x","schema":{}}]}}} | parameter.in must be `path` or `query`
path_item_key_ref | D | {"paths":{"/items":{"$ref":"#/components/pathItems/X"}}} | /items: path item key $ref is not supported
path_item_key_wrong_case | D | {"paths":{"/items":{"GET":{"operationId":"list"}}}} | /items: path item key GET is not supported
ref_outside_components_schemas | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"content":{"application/json":{"schema":{"$ref":"#/definitions/Thing"}}}}}}}} | $ref must be a string starting with `#/components/schemas/`
parameter_without_schema | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"query","name":"q"}]}}}} | parameter.schema is required
components_not_object | D | {"paths":{},"components":[]} | components must be an object
components_schemas_not_object | D | {"paths":{},"components":{"schemas":[]}} | components.schemas must be an object
parameter_required_not_boolean | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"query","name":"q","required":"yes","schema":{}}]}}}} | required must be a boolean
summary_not_string | D | {"paths":{"/items":{"get":{"operationId":"list","summary":5}}}} | GET /items ;; summary must be a string
description_not_string | D | {"paths":{"/items":{"get":{"operationId":"list","description":5}}}} | GET /items ;; description must be a string
operation_not_object | D | {"paths":{"/items":{"get":"list"}}} | GET /items ;; operation must be an object
parameter_is_ref | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"$ref":"#/components/parameters/Q"}]}}}} | parameter must be an object without $ref
component_schema_not_object | D | {"paths":{"/items":{"post":{"operationId":"make","requestBody":{"content":{"application/json":{"schema":{"$ref":"#/components/schemas/Thing"}}}}}}},"components":{"schemas":{"Thing":true}}} | components.schemas.Thing must be an object
parameter_description_not_string | D | {"paths":{"/items":{"get":{"operationId":"list","parameters":[{"in":"query","name":"q","description":5,"schema":{}}]}}}} | description must be a string
hidden_name_not_exposed | {"services":[{"id":"registry","spec_path":"spec.json","hidden":{"nope":"internal"}}]} | {"paths":{"/items":{"get":{"operationId":"list"}}}} | hidden.nope must be an operationId the spec exposes
hidden_reason_empty | {"services":[{"id":"registry","spec_path":"spec.json","hidden":{"list":" "}}]} | {"paths":{"/items":{"get":{"operationId":"list"}}}} | hidden.list must be a non-empty reason
services_empty | {"services":[]} | {"paths":{}} | services must be a list with at least one service
service_id_empty | {"services":[{"id":"","spec_path":"spec.json"}]} | {"paths":{}} | id must be a non-empty string
manifest_unknown_field | {"services":[{"id":"registry","spec_path":"spec.json","extra":1}]} | {"paths":{}} | unknown field `extra`
"##;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("catalog-input-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).expect("temporary directory is created");
    dir
}

#[test]
fn broken_inputs_name_place_field_and_fix() {
    for row in TABLE.lines().filter(|line| line.contains(" | ")) {
        let cells: Vec<&str> = row.split(" | ").collect();
        let &[name, manifest, spec, fragments] = cells.as_slice() else {
            panic!("row needs four cells: {row}");
        };
        let manifest = if manifest == "D" { DEFAULT } else { manifest };
        let dir = scratch(name);
        fs::write(dir.join("services.json"), manifest).expect("test file is written");
        fs::write(dir.join("spec.json"), spec).expect("test file is written");
        let error = catalog::write_catalog(&dir.join("services.json"), Ok(dir.clone()))
            .expect_err(name)
            .to_string();
        for fragment in fragments.split(" ;; ") {
            assert!(
                error.contains(fragment),
                "{name}: missing {fragment:?}\n{error}"
            );
        }
        fs::remove_dir_all(&dir).expect("scratch directory is removed");
    }
}

const VALID_MANIFEST: &str = r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"remove":"internal only"}}]}"#;
const VALID_SPEC: &str = r#"{"paths":{"/items":{
  "parameters":[{"in":"query","name":"page","description":"Page number","schema":{"type":"integer"}}],
  "get":{"operationId":"list"},
  "post":{"operationId":"create","requestBody":{"required":true,"content":{"application/json":{"schema":{"type":"object","properties":{"$ref":{"type":"string"}}}}}}},
  "delete":{"operationId":"remove"}}}}"#;

#[test]
fn valid_hidden_name_removes_only_its_tool_and_path_query_parameter_appears() {
    let dir: PathBuf = scratch("valid");
    fs::write(dir.join("services.json"), VALID_MANIFEST).expect("test file is written");
    fs::write(dir.join("spec.json"), VALID_SPEC).expect("test file is written");
    catalog::write_catalog(&dir.join("services.json"), Ok(dir.clone()))
        .expect("valid catalog builds");
    let bytes = fs::read(dir.join("tool_catalog.json")).expect("catalog is written");
    let output: Value = serde_json::from_slice(&bytes).expect("catalog is JSON");
    let tools = output["tools"].as_array().expect("tools is an array");
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("name is a string"))
        .collect();
    assert_eq!(names, ["registry__create", "registry__list"]);
    let page = &tools[1]["input_schema"]["properties"]["query"]["properties"]["page"];
    assert_eq!(page["description"], "Page number");
    let body = &tools[0]["input_schema"]["properties"]["body"]["properties"];
    assert_eq!(body["$ref"]["type"], "string");
    fs::remove_dir_all(&dir).expect("scratch directory is removed");
}
