use std::{env, io, path::PathBuf};

use thiserror::Error;

/// Every way the catalog build can fail.
///
/// `Spec` and `Operation` add the place. Their `Display` prints `source`, so the
/// final message names the file, then the method and route, then the cause.
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("{}: cannot read file: {source}; check that the file exists and is readable", path.display())]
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
        "OUT_DIR is not set: {source}; build through cargo, which sets OUT_DIR for build scripts"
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
    #[error(
        "cannot serialize generated catalog: {source}; report this generator bug, the catalog holds only JSON values"
    )]
    Serialize {
        #[source]
        source: serde_json::Error,
    },
    #[error("{}: manifest has no parent directory; put the manifest inside a directory", manifest.display())]
    ManifestWithoutParent { manifest: PathBuf },
    #[error(
        "duplicate generated MCP tool name: {name}; {first} and {second} both produce it; rename one operationId, or one service id if two services share it"
    )]
    DuplicateToolName {
        name: String,
        first: String,
        second: String,
    },
    #[error("OpenAPI document has no paths object; add a paths object")]
    MissingPaths,
    #[error("path item must be an object: {path}; make the path item a JSON object")]
    PathItemNotObject { path: String },
    #[error("{method} {route}: operation is not a JSON object; write the operation as an object")]
    OperationNotObject { method: String, route: String },
    #[error("operationId must be a non-empty string; add an operationId to the operation")]
    MissingOperationId,
    #[error(
        "parameters must be an array; write the parameters of the operation or of its path item as a JSON array"
    )]
    ParametersNotArray,
    #[error("parameter name is required: {location}; add a name to the parameter")]
    ParameterNameMissing { location: String },
    #[error(
        "parameter $ref is not supported: {reference}; write the parameter inline instead of referencing it"
    )]
    ParameterRef { reference: String },
    #[error("recursive schema reference: {name}; remove the reference cycle from the schema")]
    RecursiveSchema { name: String },
    #[error(
        "unknown schema reference: {name}; add the schema to components.schemas or fix the $ref"
    )]
    UnknownSchema { name: String },
    #[error(
        "schema is not a JSON object: {name}; write the schema as an object in components.schemas"
    )]
    SchemaNotObject { name: String },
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
