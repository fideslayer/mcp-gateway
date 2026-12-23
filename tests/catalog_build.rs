#[path = "../build/catalog.rs"]
mod catalog;

use std::{fs, path::PathBuf};

/// A temporary directory that is removed when the test ends, even if it fails.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("catalog-build-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).expect("temporary directory is created");
        Self(dir)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const MANIFEST: &str = r#"{"services":[{"id":"registry","spec_path":"broken-spec.json"}]}"#;
const MISSING: &str = r#"{"services":[{"id":"registry","spec_path":"missing-spec.json"}]}"#;
const NO_SPEC_PATH: &str = r#"{"services":[{"id":"registry"}]}"#;
const DUPLICATE: &str = r#"{"services":[{"id":"registry","spec_path":"a-spec.json"},{"id":"registry","spec_path":"b-spec.json"}]}"#;
const LIST: &str = r#"{"paths":{"/items":{"get":{"operationId":"list"}}}}"#;
const THINGS: &str = r#"{"paths":{"/things":{"get":{"operationId":"list"}}}}"#;
const PARAMETER: &str = r#"{"paths":{"/items":{"get":{"operationId":"list_items","parameters":[{"in":"query","schema":{"type":"string"}}]}}}}"#;
const REF: &str = r##"{"paths":{"/items":{"get":{"operationId":"list","parameters":[{"$ref":"#/components/parameters/Limit"}]}}}}"##;
const SCHEMA: &str = r##"{"components":{"schemas":{"Flag":true}},"paths":{"/items":{"post":{"operationId":"create","requestBody":{"content":{"application/json":{"schema":{"$ref":"#/components/schemas/Flag"}}}}}}}}"##;
const NOT_OBJECT: &str = r#"{"paths":{"/items":{"get":"list"}}}"#;

const PARAMETER_CAUSE: &str =
    "broken-spec.json: GET /items: parameter name is required: query; add a name to the parameter";
const MISSING_CAUSE: &str = "missing-spec.json: cannot read file: ";
const MANIFEST_FIELD: &str = "services.json: invalid content: missing field `spec_path`";
const MANIFEST_READ: &str = "services.json: cannot read file: ";
const DUPLICATE_FIRST: &str = "a-spec.json GET /items and ";
const DUPLICATE_SECOND: &str = "b-spec.json GET /things both produce it; rename one operationId";
const REF_CAUSE: &str = "broken-spec.json: GET /items: parameter $ref is not supported: \"#/components/parameters/Limit\"; write the parameter inline instead of referencing it";
const SCHEMA_CAUSE: &str = "broken-spec.json: POST /items: schema is not a JSON object: Flag; write the schema as an object in components.schemas";
const OPERATION_CAUSE: &str = "broken-spec.json: GET /items: operation is not a JSON object; write the operation as an object";
const CHECK_READ: &str = "; check that the file exists and is readable";
const FIX_JSON: &str = "; fix the JSON";

/// Each case: the manifest (empty writes none), extra files (a name ending in `/` is a directory), and fragments the error must contain.
type Case = (
    &'static str,
    &'static [(&'static str, &'static str)],
    &'static [&'static str],
);
const CASES: &[Case] = &[
    (
        MANIFEST,
        &[("broken-spec.json", PARAMETER)],
        &[PARAMETER_CAUSE],
    ),
    (MISSING, &[], &[MISSING_CAUSE, CHECK_READ]),
    (NO_SPEC_PATH, &[], &[MANIFEST_FIELD, FIX_JSON]),
    ("", &[("services.json/", "")], &[MANIFEST_READ, CHECK_READ]),
    (
        DUPLICATE,
        &[("a-spec.json", LIST), ("b-spec.json", THINGS)],
        &[DUPLICATE_FIRST, DUPLICATE_SECOND],
    ),
    (MANIFEST, &[("broken-spec.json", REF)], &[REF_CAUSE]),
    (MANIFEST, &[("broken-spec.json", SCHEMA)], &[SCHEMA_CAUSE]),
    (
        MANIFEST,
        &[("broken-spec.json", NOT_OBJECT)],
        &[OPERATION_CAUSE],
    ),
];

#[test]
fn broken_inputs_name_place_cause_and_fix() {
    for (index, (manifest, extra, fragments)) in CASES.iter().enumerate() {
        let dir = ScratchDir::new(&format!("case-{index}"));
        if !manifest.is_empty() {
            fs::write(dir.0.join("services.json"), manifest).expect("test file is written");
        }
        for &(file, contents) in *extra {
            match file.strip_suffix('/') {
                Some(name) => fs::create_dir(dir.0.join(name)).expect("test directory is created"),
                None => fs::write(dir.0.join(file), contents).expect("test file is written"),
            }
        }
        let result = catalog::write_catalog(&dir.0.join("services.json"), Ok(dir.0.clone()));
        let error = result.expect_err("broken catalog fails").to_string();
        for fragment in *fragments {
            assert!(error.contains(fragment), "missing {fragment:?}\n{error}");
        }
        assert!(error.matches(".json: ").count() <= 1, "{error}");
    }
}
