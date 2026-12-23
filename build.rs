#[path = "build/catalog.rs"]
mod catalog;

use std::{env, path::PathBuf};

fn main() {
    let manifest = PathBuf::from("openapi/services.json");
    println!("cargo:rerun-if-changed={}", manifest.display());
    if let Err(error) = catalog::write_catalog(&manifest, env::var("OUT_DIR").map(PathBuf::from)) {
        panic!("{error}");
    }
}
