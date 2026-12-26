mod authenticated_mcp_principal;
mod bearer;
mod verification;

pub use authenticated_mcp_principal::AuthenticatedMcpPrincipal;
pub(crate) use bearer::log_auth_call_failure;
pub use bearer::{McpBearerTokenValidator, authenticate_mcp_request};
pub use verification::VerifiedProfile;

#[cfg(test)]
pub(crate) mod fake_auth_service_test_support;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::log_buffer_test_support;
