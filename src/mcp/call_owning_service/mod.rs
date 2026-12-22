//! Owning-service dispatch trusts only deployment-owned catalog destinations.
//! Authenticate the MCP caller through Auth Service, check mutation capabilities,
//! and sign the selected subject/workspace. Downstream receives the internal key
//! and HMAC assertion, never the caller Authorization or arbitrary client headers.
//! Unscoped workspace discovery and the Registry workspace routes it proxies to
//! Auth Service need the caller bearer, so only those calls forward it.
//! Registry verifies the assertion and obtains current Auth Service decisions.
//! The shared HTTP client rejects redirects to prevent credential redirection.

mod authenticated_mcp_principal;
mod authorize_tool_mutation;
mod build_owning_service_request;
#[cfg(test)]
#[path = "build_owning_service_request_tests.rs"]
mod build_owning_service_request_tests;
pub(crate) mod create_discovery_catalog_result;
mod create_service_identity_assertion;
mod create_signed_service_identity_headers;
mod map_owning_service_failure_to_mcp_error;
mod owning_service_rejected_request;
mod pin_selected_workspace;
mod read_owning_service_body;
mod request_trace_code;
mod require_write_scope;
mod selected_workspace;
mod send_owning_service_request;
mod unreadable_reply;
mod verified_bearer_headers;
#[cfg(test)]
mod verified_bearer_headers_tests;

#[cfg(test)]
#[path = "call_owning_service_test_support_tests.rs"]
mod call_owning_service_test_support;
#[cfg(test)]
mod call_owning_service_tests;
#[cfg(test)]
mod create_service_identity_assertion_tests;
#[cfg(test)]
mod list_runs_query_tests;
#[cfg(test)]
mod mutation_scope_tests;
#[cfg(test)]
mod non_json_reply_tests;
#[cfg(test)]
#[path = "reply_call_fixture_tests.rs"]
mod reply_call_fixture;
#[cfg(test)]
mod response_order_tests;
#[cfg(test)]
mod unreadable_reply_log_tests;
#[cfg(test)]
mod unreadable_reply_message_tests;
#[cfg(test)]
mod unreadable_reply_tests;
#[cfg(test)]
mod workspace_discovery_tests;
#[cfg(test)]
mod workspace_path_conflict_tests;
#[cfg(test)]
mod workspace_path_tests;
#[cfg(test)]
mod workspace_query_tests;
