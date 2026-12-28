pub(super) mod approved_authorize_url;
pub(crate) mod discover_authorization_server;
#[cfg(test)]
pub(super) mod fake_idp_test_support;
mod fetch_logging;
pub(super) mod oauth_endpoints;
mod openid_configuration;

#[cfg(test)]
#[path = "discover_authorization_server_internal_url/tests.rs"]
mod discover_authorization_server_internal_url_tests;
#[cfg(test)]
mod discover_authorization_server_tests;
#[cfg(test)]
mod oauth_endpoints_tests;
