#[cfg(test)]
mod discover_authorization_server_log_tests;
mod discovery_error_fields;

pub(in crate::oauth::discovery) use discovery_error_fields::{
    issuer_host_for_log, transport_error_kind,
};
