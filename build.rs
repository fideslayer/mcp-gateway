#[path = "build/catalog.rs"]
mod catalog;

use std::{env, fs, path::PathBuf};

fn main() {
    let manifest = PathBuf::from("openapi/services.json");
    println!("cargo:rerun-if-changed={}", manifest.display());
    let catalog = catalog::generate(&manifest)
        .unwrap_or_else(|error| panic!("catalog build failed: {error}"));
    let output =
        PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is set")).join("tool_catalog.json");
    fs::write(
        &output,
        serde_json::to_vec(&catalog).expect("catalog serializes"),
    )
    .unwrap_or_else(|error| {
        panic!(
            "cannot write generated catalog to {}: {error}; check that the build output directory exists and is writable",
            output.display()
        )
    });
}
