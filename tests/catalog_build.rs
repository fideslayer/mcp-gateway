#[path = "../build/catalog.rs"]
mod catalog;

use std::{
    fs,
    path::{Path, PathBuf},
};

/// A temporary directory that is removed when the test ends, even if it fails.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("catalog-build-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).expect("temporary directory is created");
        Self(dir)
    }

    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, contents).expect("test file is written");
        path
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn build_error(manifest: &Path) -> String {
    catalog::generate(manifest)
        .err()
        .expect("broken catalog fails")
        .to_string()
}

#[test]
fn broken_spec_error_names_file_method_route_and_cause() {
    let dir = ScratchDir::new("broken-spec");
    let manifest = dir.write(
        "services.json",
        r#"{"services":[{"id":"registry","spec_path":"broken-spec.json"}]}"#,
    );
    dir.write(
        "broken-spec.json",
        r#"{"paths":{"/items":{"get":{"operationId":"list_items","parameters":[{"in":"query","schema":{"type":"string"}}]}}}}"#,
    );

    let message = build_error(&manifest);

    assert!(message.contains("broken-spec.json"), "{message}");
    assert!(message.contains("GET"), "{message}");
    assert!(message.contains("/items"), "{message}");
    assert!(
        message.contains("parameter name is required: query"),
        "{message}"
    );
    assert!(message.contains("add a name to the parameter"), "{message}");
    assert_eq!(message.matches("broken-spec.json").count(), 1, "{message}");
}

#[test]
fn missing_spec_file_error_names_file_and_spec_path() {
    let dir = ScratchDir::new("missing-spec");
    let manifest = dir.write(
        "services.json",
        r#"{"services":[{"id":"registry","spec_path":"missing-spec.json"}]}"#,
    );

    let message = build_error(&manifest);

    assert!(message.contains("missing-spec.json"), "{message}");
    assert!(message.contains("spec_path"), "{message}");
}

#[test]
fn duplicate_tool_name_error_names_both_operations() {
    let dir = ScratchDir::new("duplicate-name");
    let manifest = dir.write(
        "services.json",
        r#"{"services":[{"id":"registry","spec_path":"spec.json"}]}"#,
    );
    dir.write(
        "spec.json",
        r#"{"paths":{"/items":{"get":{"operationId":"list"}},"/things":{"get":{"operationId":"list"}}}}"#,
    );

    let message = build_error(&manifest);

    assert!(message.contains("registry__list"), "{message}");
    assert!(message.contains("GET /items"), "{message}");
    assert!(message.contains("GET /things"), "{message}");
}
