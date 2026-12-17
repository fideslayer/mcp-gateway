mod approval_token;
mod approve_redirect;
mod approved_authorize_url;
mod authorization_server_metadata;
mod authorize_query;
mod authorize_redirect;
mod binding_cookie;
mod browser_error_page;
mod callback_redirect;
mod discover_authorization_server;
mod encode_form;
mod error_redirect;
#[cfg(test)]
mod fake_idp_test_support;
mod found_redirect;
mod gateway_callback_uri;
mod gateway_origin;
mod loopback_redirect_uri;
mod oauth_endpoints;
mod oauth_error;
mod oauth_routes;
mod pending_authorization_store;
mod register_client;
mod token_form_fields;
mod token_proxy;

#[cfg(test)]
mod approve_audience_tests;
#[cfg(test)]
mod approve_redirect_tests;
#[cfg(test)]
mod approve_rejection_tests;
#[cfg(test)]
mod approve_test_support;
#[cfg(test)]
mod authorization_server_metadata_tests;
#[cfg(test)]
mod authorize_redirect_tests;
#[cfg(test)]
mod authorize_reject_tests;
#[cfg(test)]
mod authorize_validation_tests;
#[cfg(test)]
mod browser_error_page_tests;
#[cfg(test)]
mod callback_expiry_tests;
#[cfg(test)]
mod callback_redirect_tests;
#[cfg(test)]
mod discover_authorization_server_tests;
#[cfg(test)]
mod loopback_redirect_uri_tests;
#[cfg(test)]
mod oauth_discovery_challenge_tests;
#[cfg(test)]
mod oauth_discovery_metadata_tests;
#[cfg(test)]
mod oauth_discovery_test_support;
#[cfg(test)]
mod oauth_endpoints_tests;
#[cfg(test)]
mod oauth_request_test_support;
#[cfg(test)]
mod oauth_test_state;
#[cfg(test)]
mod pending_authorization_store_tests;
#[cfg(test)]
mod register_client_tests;
#[cfg(test)]
mod register_no_auth0_tests;
#[cfg(test)]
mod token_auth0_passthrough_tests;
#[cfg(test)]
mod token_form_fields_tests;
#[cfg(test)]
mod token_proxy_tests;

pub(crate) use discover_authorization_server::DiscoveredEndpoints;
pub(crate) use gateway_origin::gateway_origin;
pub use oauth_routes::oauth_routes;
pub use pending_authorization_store::PendingAuthorizationStore;
