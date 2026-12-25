#[path = "build/catalog.rs"]
mod catalog;
#[path = "build/error_response.rs"]
mod error_response;
#[path = "build/error_response_error.rs"]
mod error_response_error;

use std::{env, path::PathBuf};

fn main() {
    let manifest = PathBuf::from("openapi/services.json");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rerun-if-changed={}", error_response::CONTRACT);
    let written = env::var("OUT_DIR")
        .map_err(error_response_error::ErrorResponseError::OutDir)
        .and_then(|dir| error_response::write_error_response(&PathBuf::from(dir)));
    if let Err(error) = written {
        panic!("{error}");
    }
    if let Err(error) = catalog::write_catalog(&manifest, env::var("OUT_DIR").map(PathBuf::from)) {
        panic!("{error}");
    }
}
