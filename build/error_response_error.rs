use std::{env, io, path::PathBuf};

use thiserror::Error;

/// Every way the error body generation can fail. Each names the fix.
#[derive(Debug, Error)]
pub(crate) enum ErrorResponseError {
    #[error("OUT_DIR is not set, run this through cargo: {0}")]
    OutDir(#[source] env::VarError),
    #[error("cannot read {path}, run `git submodule update --init`: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("{path} is not JSON, restore the pinned submodule: {source}")]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("ErrorResponse in the contract has no required fields, update the gateway")]
    NoFields,
    #[error("ErrorResponse.{0} is no longer a string, update the gateway")]
    NotAString(String),
    #[error("cannot write {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
}
