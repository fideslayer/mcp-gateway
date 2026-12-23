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
const DUPLICATE_SPEC: &str = r#"{"paths":{"/items":{"get":{"operationId":"list"}},"/other":{"get":{"operationId":"list"}}}}"#;
const UNKNOWN: &str =
    r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"gone":"reason"}}]}"#;
const BLANK: &str =
    r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"list":"  "}}]}"#;
const MISSPELLED: &str =
    r#"{"services":[{"id":"registry","spec_path":"spec.json","hiden":{"list":"internal only"}}]}"#;
const VALID: &str =
    r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"list":"internal only"}}]}"#;

/// Runs the catalog build on `manifest` and `spec` in a scratch directory named `name`.
/// Returns the tool names of the written catalog, or the build error.
fn build(name: &str, manifest: &str, spec: &str) -> Result<Vec<String>, catalog::CatalogError> {
    let dir = ScratchDir(
        std::env::temp_dir().join(format!("catalog-hidden-{name}-{}", std::process::id())),
    );
    fs::create_dir_all(&dir.0).expect("temporary directory is created");
    fs::write(dir.0.join("services.json"), manifest).expect("test file is written");
    fs::write(dir.0.join("spec.json"), spec).expect("test file is written");
    catalog::write_catalog(&dir.0.join("services.json"), Ok(dir.0.clone()))?;
    let bytes = fs::read(dir.0.join("tool_catalog.json")).expect("catalog is written");
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("catalog is JSON");
    Ok(json["tools"]
        .as_array()
        .expect("tools is an array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("name is a string").to_owned())
        .collect())
}

#[test]
fn unknown_hidden_name_names_file_service_name_and_fix() {
    let error = build("unknown", UNKNOWN, SPEC)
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
    let error = build("blank", BLANK, SPEC)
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
fn misspelled_manifest_key_fails_the_build() {
    for (manifest, key) in [(MISSPELLED, "hiden"), (r#"{"services":[],"x":1}"#, "x")] {
        let error = build("misspelled", manifest, SPEC).expect_err("unknown key fails");
        assert!(format!("{error}").contains(&format!("unknown field `{key}`")));
    }
}

#[test]
fn valid_hidden_name_removes_only_that_tool_from_the_catalog() {
    let names = build("valid", VALID, SPEC).expect("valid hidden name builds");

    assert_eq!(names, ["registry__create"]);
}

#[test]
fn hidden_operation_id_that_appears_twice_fails_the_build() {
    let error = build("duplicate", VALID, DUPLICATE_SPEC).expect_err("duplicate fails");
    let text = error.to_string();

    assert!(text.contains("duplicate generated MCP tool name: registry__list;"));
    assert!(text.ends_with("; rename one operationId, or one service id if two services share it"));
}
