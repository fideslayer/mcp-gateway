use thiserror::Error;

/// A service entry in openapi/services.json, or its `hidden` list, that the catalog build rejects.
#[derive(Debug, Error)]
pub enum ServiceManifestError {
    #[error(
        "service {service} hides {operation}, which is not an exposed operation of this service; remove or rename it"
    )]
    UnknownOperation { service: String, operation: String },
    #[error(
        "service {service} hides {operation} with an empty reason; write the reason of the hidden operation"
    )]
    EmptyReason { service: String, operation: String },
    #[error(
        "service {service} hides {operation}, which the spec declares more than once; give each operation its own operationId in the spec"
    )]
    DuplicateOperation { service: String, operation: String },
}
