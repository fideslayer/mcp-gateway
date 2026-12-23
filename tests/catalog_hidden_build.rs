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

const SPEC: &str = r#"{"paths":{"/items":{"get":{"operationId":"list"}}}}"#;
const MANIFEST: &str =
    r#"{"services":[{"id":"registry","spec_path":"spec.json","hidden":{"gone":"reason"}}]}"#;

#[test]
fn unknown_hidden_name_names_file_service_name_and_fix() {
    let dir =
        ScratchDir(std::env::temp_dir().join(format!("catalog-hidden-{}", std::process::id())));
    fs::create_dir_all(&dir.0).expect("temporary directory is created");
    fs::write(dir.0.join("services.json"), MANIFEST).expect("test file is written");
    fs::write(dir.0.join("spec.json"), SPEC).expect("test file is written");

    let error = catalog::write_catalog(&dir.0.join("services.json"), Ok(dir.0.clone()))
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
