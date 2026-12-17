pub(super) mod approved_authorize_url;
pub(crate) mod discover_authorization_server;
#[cfg(test)]
pub(super) mod fake_idp_test_support;
pub(super) mod oauth_endpoints;

#[cfg(test)]
mod discover_authorization_server_tests;
#[cfg(test)]
mod oauth_endpoints_tests;
