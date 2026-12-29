mod authenticated_mcp_principal;
mod bearer;
mod log_unusable_verification;
mod sign_in_outage;
mod verification;

pub use authenticated_mcp_principal::AuthenticatedMcpPrincipal;
pub use bearer::{McpBearerTokenValidator, authenticate_mcp_request};
pub use verification::VerifiedProfile;

#[cfg(test)]
pub(crate) mod fake_auth_service_test_support;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::log_buffer_test_support;

#[cfg(test)]
mod validate_mcp_bearer_token_outage_tests;

#[cfg(test)]
mod authenticate_mcp_request_test_support;
#[cfg(test)]
mod authenticate_mcp_request_tests;
#[cfg(test)]
mod validate_mcp_bearer_token_throttle_tests;
