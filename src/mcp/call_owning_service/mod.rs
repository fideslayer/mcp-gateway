mod authenticated_mcp_principal;
mod authorize_tool_mutation;
mod build_owning_service_request;
#[cfg(test)]
#[path = "build_owning_service_request_tests.rs"]
mod build_owning_service_request_tests;
mod create_discovery_catalog_result;
mod create_service_identity_assertion;
mod create_signed_service_identity_headers;
mod map_owning_service_failure_to_mcp_error;
mod pin_selected_workspace;
mod require_write_scope;
mod selected_workspace;
mod send_owning_service_request;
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
mod mutation_scope_tests;
#[cfg(test)]
mod workspace_discovery_tests;
#[cfg(test)]
mod workspace_path_tests;
#[cfg(test)]
mod workspace_query_tests;
