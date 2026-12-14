//! Where the export came from, so consumers can tell a reproducible artifact from a local one.
use std::{fs, path::Path, process::Command};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub(super) fn source(
    root: &Path,
    mut upstream_hash: Sha256,
) -> Result<Value, Box<dyn std::error::Error>> {
    let registry = root.join("openapi/contracts/registry");
    let registry_revision = git(&registry, &["rev-parse", "HEAD"])?;
    for name in super::legacy::SOURCES {
        upstream_hash.update(name.as_bytes());
        upstream_hash.update(fs::read(
            registry.join("src/modules/api/routes/mcp").join(name),
        )?);
    }
    let revision = git(root, &["rev-parse", "HEAD"])?;
    let reachable = !git(root, &["branch", "-r", "--contains", "HEAD"])?.is_empty();
    let files = git(
        root,
        &["ls-files", "--cached", "--others", "--exclude-standard"],
    )?;
    let mut source_hash = Sha256::new();
    let mut files: Vec<_> = files.lines().collect();
    files.sort_unstable();
    files.dedup();
    for file in files {
        let path = root.join(file);
        if path.is_file() {
            source_hash.update(file.as_bytes());
            source_hash.update([0]);
            source_hash.update(fs::read(path)?);
            source_hash.update([0]);
        }
    }
    let dirty = !git(root, &["status", "--porcelain", "--untracked-files=all"])?.is_empty();
    Ok(
        json!({"base_commit": revision, "dirty": dirty, "source_sha256": format!("{:x}", source_hash.finalize()), "upstream_contract_sha256": format!("{:x}", upstream_hash.finalize()), "upstream_registry_commit": registry_revision, "source_revision_on_remote_tracking_ref": reachable, "clone_reproducible": !dirty && reachable}),
    )
}

fn git(root: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("git").current_dir(root).args(args).output()?;
    if !output.status.success() {
        return Err("git metadata command failed".into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
