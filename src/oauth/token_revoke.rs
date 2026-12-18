use std::sync::Arc;

use axum::{
    extract::{Form, State, rejection::FormRejection},
    http::{HeaderMap, StatusCode},
    response::Response,
};

use super::{
    discovery::oauth_endpoints::resolve_revocation, encode_form::encode_form,
    oauth_error::oauth_error, token_revoke_upstream_response::gateway_answer,
};
use crate::mcp::AppState;

/// RFC 7009 revocation. Forwards only `token` and a known `token_type_hint` to Auth0,
/// with the configured public client. A malformed form answers 400 `invalid_request`.
/// An access_token hint also returns 200, although Auth0 revokes refresh tokens only.
pub async fn revoke(
    State(state): State<Arc<AppState>>,
    form: Result<Form<Vec<(String, String)>>, FormRejection>,
) -> Response {
    let Ok(Form(fields)) = form else {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    };
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "oauth_not_configured");
    };
    let tokens: Vec<&String> = fields
        .iter()
        .filter(|(key, _)| key == "token")
        .map(|(_, value)| value)
        .collect();
    let [token] = tokens.as_slice() else {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    };
    if token.is_empty() {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    }
    let hints: Vec<&String> = fields
        .iter()
        .filter(|(key, _)| key == "token_type_hint")
        .map(|(_, value)| value)
        .collect();
    if hints.len() > 1 {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    }
    let mut form = vec![("token".to_owned(), token.to_string())];
    if let Some(hint) = hints
        .first()
        .filter(|hint| matches!(hint.as_str(), "refresh_token" | "access_token"))
    {
        form.push(("token_type_hint".to_owned(), hint.to_string()));
    }
    form.push(("client_id".into(), client_id.into()));
    let upstream = resolve_revocation(&state).await;
    let mut trace_headers = HeaderMap::new();
    crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
    let Ok(response) = state
        .client
        .post(upstream)
        .headers(trace_headers)
        .header(
            axum::http::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(encode_form(&form))
        .send()
        .await
    else {
        tracing::warn!(reason = "unreachable", "token revocation upstream failed");
        return oauth_error(StatusCode::BAD_GATEWAY, "temporarily_unavailable");
    };
    gateway_answer(response).await
}
