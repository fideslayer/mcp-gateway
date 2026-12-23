#[cfg(test)]
mod discover_authorization_server_rejected_document_log_tests;
#[cfg(test)]
mod discover_authorization_server_rejected_endpoint_log_tests;
#[cfg(test)]
mod discover_authorization_server_send_failure_log_tests;
#[cfg(test)]
mod discover_authorization_server_status_log_tests;
#[cfg(test)]
mod discover_authorization_server_trace_context_tests;
mod discovery_error_fields;
#[cfg(test)]
mod discovery_log_test_support;

pub(in crate::oauth::discovery) use crate::trusted_http_client::transport_error_kind;
pub(in crate::oauth::discovery) use discovery_error_fields::issuer_host_for_log;
