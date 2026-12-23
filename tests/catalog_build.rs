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
const SPEC: &str = r#"{"paths":{"/items":{"get":{"operationId":"list_items","parameters":[{"in":"query","schema":{"type":"string"}}]}}}}"#;
const MISSING: &str = r#"{"services":[{"id":"registry","spec_path":"missing-spec.json"}]}"#;
const DUPLICATE_MANIFEST: &str = r#"{"services":[{"id":"registry","spec_path":"a-spec.json"},{"id":"registry","spec_path":"b-spec.json"}]}"#;
const LIST: &str = r#"{"paths":{"/items":{"get":{"operationId":"list"}}}}"#;
const THINGS: &str = r#"{"paths":{"/things":{"get":{"operationId":"list"}}}}"#;

/// Writes the case files and returns the build error text. A name ending in `/` is a directory.
fn run(name: &str, files: &[(&str, &str)]) -> String {
    let dir = ScratchDir::new(name);
    for &(file, contents) in files {
        if let Some(dir_name) = file.strip_suffix('/') {
            fs::create_dir(dir.0.join(dir_name)).expect("test directory is created");
        } else {
            fs::write(dir.0.join(file), contents).expect("test file is written");
        }
    }
    let error = catalog::generate(&dir.0.join("services.json"));
    error.err().expect("broken catalog fails").to_string()
}

fn assert_contains(error: &str, text: &str) {
    assert!(error.contains(text), "missing {text:?}\n{error}");
}

#[test]
fn broken_parameter_names_spec_cause_and_fix() {
    let error = run(
        "broken-parameter",
        &[("services.json", MANIFEST), ("broken-spec.json", SPEC)],
    );
    assert_contains(
        &error,
        "broken-spec.json: GET /items: parameter name is required: query; add a name to the parameter",
    );
    assert_eq!(error.matches("broken-spec.json").count(), 1, "{error}");
}

#[test]
fn missing_spec_file_names_path_and_field() {
    let error = run("missing-spec-file", &[("services.json", MISSING)]);
    assert_contains(&error, "missing-spec.json: cannot read file: No such file");
    assert_contains(&error, "spec_path");
}

#[test]
fn manifest_missing_spec_path_names_field_and_fix() {
    let manifest = r#"{"services":[{"id":"registry"}]}"#;
    let error = run("manifest-missing-spec-path", &[("services.json", manifest)]);
    assert_contains(
        &error,
        "services.json: invalid content: missing field `spec_path`",
    );
    assert_contains(&error, "fix the JSON or add the missing field");
}

#[test]
fn unreadable_manifest_names_path_and_fix() {
    let error = run("unreadable-manifest", &[("services.json/", "")]);
    assert_contains(&error, "services.json: cannot read file: ");
    assert_contains(&error, "check that the file exists");
}

#[test]
fn duplicate_tool_name_names_both_specs_and_fix() {
    let files = [
        ("services.json", DUPLICATE_MANIFEST),
        ("a-spec.json", LIST),
        ("b-spec.json", THINGS),
    ];
    let error = run("duplicate-tool-name", &files);
    assert_contains(&error, "a-spec.json GET /items and ");
    assert_contains(
        &error,
        "b-spec.json GET /things both produce it; rename one operationId",
    );
}
