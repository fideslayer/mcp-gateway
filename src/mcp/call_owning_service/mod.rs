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
#[path = "build_owning_service_request_path_value_tests.rs"]
mod build_owning_service_request_path_value_tests;
#[cfg(test)]
#[path = "build_owning_service_request_template_tests.rs"]
mod build_owning_service_request_template_tests;
#[cfg(test)]
#[path = "build_owning_service_request_tests.rs"]
mod build_owning_service_request_tests;
pub(crate) mod create_discovery_catalog_result;
mod create_service_identity_assertion;
mod create_signed_service_identity_headers;
mod dropped_discovery_token_log;
mod log_refused_path_parameter;
mod map_owning_service_failure_to_tool_error;
pub(crate) use map_owning_service_failure_to_tool_error::service_fault;
#[cfg(test)]
#[path = "owning_service_rejection_log_tests.rs"]
mod owning_service_rejection_log_tests;
mod pin_selected_workspace;
mod read_owning_service_body;
mod rejected_request_reply;
mod require_write_scope;
mod selected_workspace;
mod send_owning_service_request;
pub(crate) mod tool_error;
mod unreachable_tool_error;
mod unreadable_reply;
mod verified_bearer_headers;
#[cfg(test)]
mod verified_bearer_headers_tests;

#[cfg(test)]
mod bodyless_request_tests;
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
mod signed_context_name_encoding_tests;
#[cfg(test)]
mod signed_context_name_tests;
#[cfg(test)]
mod timeout_tests;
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

#[cfg(test)]
mod authorize_tool_mutation_status_tests;
#[cfg(test)]
mod authorize_tool_mutation_tests;

#[cfg(test)]
mod authorize_mutation_trace_tests;
#[cfg(test)]
mod authorize_tool_mutation_throttle_tests;
#[cfg(test)]
mod authorize_tool_mutation_trace_tests;
#[cfg(test)]
mod router_trace_app;
#[cfg(test)]
mod router_trace_tests;
