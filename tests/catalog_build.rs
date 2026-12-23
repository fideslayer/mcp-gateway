#[path = "../build/catalog.rs"]
mod catalog;

use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn broken_spec_error_names_file_method_route_and_cause() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock is after the epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("catalog-build-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("temporary directory is created");
    let manifest = dir.join("services.json");
    fs::write(
        &manifest,
        r#"{"services":[{"id":"registry","spec_path":"broken-spec.json"}]}"#,
    )
    .expect("manifest is written");
    fs::write(
        dir.join("broken-spec.json"),
        r#"{"paths":{"/items":{"get":{"operationId":"list_items","parameters":[{"in":"query","schema":{"type":"string"}}]}}}}"#,
    )
    .expect("spec is written");

    let result = catalog::generate(&manifest).err();
    fs::remove_dir_all(&dir).expect("temporary directory is removed");
    let message = result.expect("broken spec fails").to_string();

    assert!(message.contains("broken-spec.json"), "{message}");
    assert!(message.contains("GET"), "{message}");
    assert!(message.contains("/items"), "{message}");
    assert!(
        message.contains("parameter name is required: query"),
        "{message}"
    );
    assert_eq!(message.matches("broken-spec.json").count(), 1, "{message}");
}
