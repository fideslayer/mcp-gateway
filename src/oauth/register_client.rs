use std::sync::Arc;

use axum::{
    Json,
    body::Bytes,
    extract::{State, rejection::BytesRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;

use super::{client_redirect_uri::is_allowed_client_redirect_uri, oauth_error::oauth_error};
use crate::error_reply::OAuthError;
use crate::mcp::AppState;

#[derive(Deserialize)]
struct RegistrationRequest {
    redirect_uris: Vec<String>,
}

/// RFC 7591. Every client gets the shared public client id; Auth0 is never called.
pub async fn register_client(
    State(state): State<Arc<AppState>>,
    body: Result<Bytes, BytesRejection>,
) -> Response {
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, OAuthError::NotConfigured);
    };
    let body = match body {
        Ok(body) => body,
        Err(rejection) if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE => {
            return oauth_error(rejection.status(), OAuthError::TooLarge);
        }
        Err(rejection) => return oauth_error(rejection.status(), OAuthError::InvalidRequest),
    };
    let Ok(request) = serde_json::from_slice::<RegistrationRequest>(&body) else {
        return oauth_error(StatusCode::BAD_REQUEST, OAuthError::InvalidClientMetadata);
    };
    let valid = !request.redirect_uris.is_empty()
        && request
            .redirect_uris
            .iter()
            .all(|uri| is_allowed_client_redirect_uri(uri));
    if !valid {
        return oauth_error(StatusCode::BAD_REQUEST, OAuthError::InvalidRedirectUri);
    }
    (
        StatusCode::CREATED,
        Json(json!({
            "client_id": client_id,
            "redirect_uris": request.redirect_uris,
            "token_endpoint_auth_method": "none",
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"],
        })),
    )
        .into_response()
}
