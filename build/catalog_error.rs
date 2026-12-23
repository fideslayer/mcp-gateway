use std::{env, fmt, io, path::PathBuf};

use thiserror::Error;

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

/// Every way the catalog build can fail; `InFile` and `Operation` name the place.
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
    #[error("cannot read OUT_DIR: {source}; build through cargo with a Unicode target path")]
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
    #[error("path item must be an object: {path}; make the path item a JSON object")]
    PathItemNotObject { path: String },
    #[error(
        "{route}: path item key {key} is not supported; remove it, or use get, put, post, delete, patch, parameters, summary, description, servers, or x-* other than x-mcp-*, which go on an operation"
    )]
    UnsupportedPathKey { route: String, key: String },
    #[error("{field} must be {expected}; fix {field} and rebuild")]
    WrongShape {
        field: String,
        expected: &'static str,
    },
    #[error("{field} is required; add {field} and rebuild")]
    MissingField { field: &'static str },
    #[error("parameter name is required: {location}; add a name to the parameter")]
    ParameterNameMissing { location: String },
    #[error("duplicate parameter: {location} {name} is listed twice in one list; keep one")]
    DuplicateParameter { location: String, name: String },
    #[error("{route} path-level parameters: {source}")]
    PathLevel { route: String, source: Box<Self> },
    #[error("recursive schema reference: {name}; remove the reference cycle from the schema")]
    RecursiveSchema { name: String },
    #[error(
        "schema reference is unknown or unsupported: {name}; reference a whole schema in components.schemas, and add it there if missing"
    )]
    UnknownSchema { name: String },
    #[error("{}: {source}", file.display())]
    InFile {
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
