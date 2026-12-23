#[path = "../build/catalog.rs"]
mod catalog;

use std::{fs, path::PathBuf};

/// A temporary directory that is removed when the test ends, even if it fails.
struct ScratchDir(PathBuf);

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const SPEC: &str =
    r#"{"paths":{"/items":{"get":{"operationId":"list"},"post":{"operationId":"create"}}}}"#;
const UNKNOWN: &str =
    r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"gone":"reason"}}]}"#;
const BLANK: &str =
    r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"list":"  "}}]}"#;
const VALID: &str =
    r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"list":"internal only"}}]}"#;

/// Runs the catalog build on `manifest` and the fixture spec in a scratch directory named `name`.
fn build(name: &str, manifest: &str) -> (ScratchDir, Result<(), catalog::CatalogError>) {
    let dir = ScratchDir(
        std::env::temp_dir().join(format!("catalog-hidden-{name}-{}", std::process::id())),
    );
    fs::create_dir_all(&dir.0).expect("temporary directory is created");
    fs::write(dir.0.join("services.json"), manifest).expect("test file is written");
    fs::write(dir.0.join("spec.json"), SPEC).expect("test file is written");
    let result = catalog::write_catalog(&dir.0.join("services.json"), Ok(dir.0.clone()));
    (dir, result)
}

#[test]
fn unknown_hidden_name_names_file_service_name_and_fix() {
    let (_dir, result) = build("unknown", UNKNOWN);
    let error = result
        .expect_err("unknown hidden name fails the build")
        .to_string();

    assert!(
        error.contains(
            "services.json: service registry hides gone, which is not an exposed operation of this service"
        ),
        "{error}"
    );
    assert!(error.ends_with("; remove or rename it"), "{error}");
}

#[test]
fn blank_hidden_reason_fails_the_build_and_names_the_fix() {
    let (_dir, result) = build("blank", BLANK);
    let error = result
        .expect_err("blank hidden reason fails the build")
        .to_string();

    assert!(
        error.contains("services.json: service registry hides list with an empty reason"),
        "{error}"
    );
    assert!(
        error.ends_with("; write the reason of the hidden operation"),
        "{error}"
    );
}

#[test]
fn valid_hidden_name_removes_only_that_tool_from_the_catalog() {
    let (dir, result) = build("valid", VALID);
    result.expect("valid hidden name builds");
    let bytes = fs::read(dir.0.join("tool_catalog.json")).expect("catalog is written");
    let catalog: serde_json::Value = serde_json::from_slice(&bytes).expect("catalog is JSON");
    let names: Vec<&str> = catalog["tools"]
        .as_array()
        .expect("tools is an array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("name is a string"))
        .collect();

    assert_eq!(names, ["registry__create"]);
}
