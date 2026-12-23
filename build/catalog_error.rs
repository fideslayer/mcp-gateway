use std::{env, fmt, io, path::PathBuf};

use thiserror::Error;

/// The file, method and route of one operation.
#[derive(Clone, Debug)]
pub struct Place {
    pub file: PathBuf,
    pub method: String,
    pub route: String,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {} {}", self.file.display(), self.method, self.route)
    }
}

/// Every way the catalog build can fail.
///
/// `Spec`, `Operation` and `DuplicateToolName` name the place of the failure.
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("{}: cannot read file: {source}; check that the file exists and is readable; for a spec file from a submodule, run `git submodule update --init --recursive`", path.display())]
    ReadFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{}: invalid content: {source}; fix the JSON", path.display())]
    ParseJson {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error(
        "cannot read OUT_DIR: {source}; build through cargo with a target directory whose path is valid Unicode"
    )]
    MissingOutDir {
        #[source]
        source: env::VarError,
    },
    #[error("{}: cannot write generated catalog: {source}; check that the output directory exists and is writable", path.display())]
    WriteCatalog {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot serialize generated catalog: {source}; report this generator bug")]
    Serialize {
        #[source]
        source: serde_json::Error,
    },
    #[error(
        "duplicate generated MCP tool name: {name}; {first} and {second} both produce it; rename one operationId, or one service id if two services share it"
    )]
    DuplicateToolName {
        name: String,
        first: Box<Place>,
        second: Box<Place>,
    },
    #[error("OpenAPI document has no paths object; add a paths object")]
    MissingPaths,
    #[error("path item must be an object: {path}; make the path item a JSON object")]
    PathItemNotObject { path: String },
    #[error("operationId must be a non-empty string; add an operationId to the operation")]
    MissingOperationId,
    #[error(
        "parameters must be an array; write the parameters of the operation or of its path item as a JSON array"
    )]
    ParametersNotArray,
    #[error("parameter name is required: {location}; add a name to the parameter")]
    ParameterNameMissing { location: String },
    #[error("recursive schema reference: {name}; remove the reference cycle from the schema")]
    RecursiveSchema { name: String },
    #[error(
        "schema reference is unknown or unsupported: {name}; reference a whole schema in components.schemas, and add it there if missing"
    )]
    UnknownSchema { name: String },
    #[error("{}: service {} hides unknown operation {}; remove or rename it", .0.display(), .1, .2)]
    UnknownHiddenOperation(PathBuf, String, String),
    #[error("{}: {source}", file.display())]
    Spec {
        file: PathBuf,
        #[source]
        source: Box<Self>,
    },
    #[error("{method} {route}: {source}")]
    Operation {
        method: String,
        route: String,
        #[source]
        source: Box<Self>,
    },
    #[error("catalog build failed: {source}")]
    Build {
        #[source]
        source: Box<Self>,
    },
}
