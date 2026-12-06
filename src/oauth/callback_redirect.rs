use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use reqwest::Url;
use serde::Deserialize;

use super::found_redirect::found_redirect;
use crate::mcp::AppState;

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

/// Auth0 lands here. Forwards the code, or the Auth0 error, to the client's loopback URI.
pub async fn callback(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CallbackQuery>,
) -> Response {
    let Some(pending) = query
        .state
        .as_deref()
        .and_then(|gateway_state| state.oauth_pending.take(gateway_state))
    else {
        return (
            StatusCode::BAD_REQUEST,
            "unknown or expired authorization state",
        )
            .into_response();
    };
    let Ok(mut client_url) = Url::parse(&pending.client_redirect_uri) else {
        return (StatusCode::BAD_REQUEST, "invalid client redirect_uri").into_response();
    };
    let mut params = Vec::new();
    if let Some(error) = query.error {
        params.push(("error", error));
        params.extend(
            query
                .error_description
                .map(|text| ("error_description", text)),
        );
    } else if let Some(code) = query.code {
        params.push(("code", code));
    } else {
        params.push(("error", "server_error".to_owned()));
    }
    params.extend(pending.client_state.map(|value| ("state", value)));
    client_url.query_pairs_mut().extend_pairs(params);
    found_redirect(client_url.as_str())
}
