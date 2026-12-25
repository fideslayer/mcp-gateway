//! Guard: every outgoing HTTP call starts from `gateway_observability::request`, so a new call
//! site cannot leave the trace behind. The check counts `.send()` calls against helper calls per
//! source file; test files are skipped because they may send with a bare client on purpose.

use std::{
    fs,
    path::{Path, PathBuf},
};

const SEND: &str = ".send()";
const HELPER: &str = "gateway_observability::request(";

/// True when a source file sends more requests than it starts with the traced helper.
fn has_untraced_send(text: &str) -> bool {
    text.matches(SEND).count() > text.matches(HELPER).count()
}

fn production_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            production_sources(&path, out);
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.extension().is_some_and(|ext| ext == "rs") && !name.ends_with("_tests.rs") {
            out.push(path);
        }
    }
}

#[test]
fn a_send_without_the_traced_helper_is_detected() {
    assert!(has_untraced_send("client.get(url).send().await"));
    assert!(!has_untraced_send(
        "gateway_observability::request(client, Method::GET, url).send().await"
    ));
}

#[test]
fn every_outgoing_send_starts_from_the_traced_helper() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    production_sources(&src, &mut files);
    assert!(
        !files.is_empty(),
        "no source files were found under {}",
        src.display()
    );

    let untraced: Vec<String> = files
        .iter()
        .filter(|file| has_untraced_send(&fs::read_to_string(file).unwrap()))
        .map(|file| file.display().to_string())
        .collect();
    assert!(
        untraced.is_empty(),
        "these files send an outgoing call without gateway_observability::request:\n{}",
        untraced.join("\n")
    );
}
