mod authenticate_mcp_request;
mod authenticated_mcp_principal;
mod authenticated_principal_from_verification_response;
mod authentication_service_verification_response;
mod log_rejected_verification;
mod validate_mcp_bearer_token;

pub use authenticate_mcp_request::authenticate_mcp_request;
pub use authenticated_mcp_principal::AuthenticatedMcpPrincipal;
pub use authentication_service_verification_response::VerifiedProfile;
pub(crate) use log_rejected_verification::log_auth_call_failure;
pub use validate_mcp_bearer_token::McpBearerTokenValidator;

#[cfg(test)]
mod authentication_capability_tests;
#[cfg(test)]
pub(crate) mod fake_auth_service_test_support;
#[cfg(test)]
pub(crate) mod log_buffer_test_support;
#[cfg(test)]
mod validate_mcp_bearer_token_log_tests;
#[cfg(test)]
mod validate_mcp_bearer_token_tests;
#[cfg(test)]
mod validate_mcp_bearer_token_verify_request_tests;
