use thiserror::Error;

/// A `hidden` entry of a service in openapi/services.json that the catalog build rejects.
#[derive(Debug, Error)]
pub enum HiddenError {
    #[error(
        "service {service} hides {operation}, which is not an exposed operation of this service; remove or rename it"
    )]
    UnknownOperation { service: String, operation: String },
    #[error(
        "service {service} hides {operation} with an empty reason; write the reason of the hidden operation"
    )]
    EmptyReason { service: String, operation: String },
}
