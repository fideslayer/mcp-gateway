use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, HeaderValue, Method, Request, StatusCode, header::RETRY_AFTER},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::gateway_request_trace::mark_request_span_failed;

use super::{McpBearerTokenValidator, validate_mcp_bearer_token::BearerTokenError};

pub async fn authenticate_mcp_request(
    State(token_validator): State<Arc<McpBearerTokenValidator>>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    // Exact match only: a prefix exemption would let `/mcp/.well-known/x` reach tools.
    let public_metadata = matches!(request.method(), &Method::GET | &Method::OPTIONS)
        && request.uri().path() == "/mcp/.well-known/oauth-protected-resource";
    let under_mcp = request.uri().path() == "/mcp" || request.uri().path().starts_with("/mcp/");
    if !under_mcp || public_metadata {
        return next.run(request).await;
    }
    match token_validator
        .validate_mcp_bearer_token(request.headers())
        .await
    {
        Ok((principal, profile)) => {
            request.extensions_mut().insert(principal);
            request.extensions_mut().insert(profile);
            next.run(request).await
        }
        Err(BearerTokenError::ServiceUnavailable(retry_after)) => {
            // Our outage, not a refused token: no WWW-Authenticate, so a client keeps its token.
            mark_request_span_failed(request.extensions());
            (
                StatusCode::SERVICE_UNAVAILABLE,
                [(RETRY_AFTER, retry_after.to_string())],
                "Sign-in is temporarily unavailable. Try again shortly.",
            )
                .into_response()
        }
        Err(BearerTokenError::Rejected(message)) => {
            // The reason is a fixed, credential-free label; never log the token.
            tracing::warn!(reason = message, "mcp bearer token rejected");
            let mut headers = HeaderMap::new();
            let challenge = format!(
                "Bearer resource_metadata=\"{}\"",
                token_validator.metadata_url
            );
            if let Ok(value) = HeaderValue::from_str(&challenge) {
                headers.insert("www-authenticate", value);
            }
            (StatusCode::UNAUTHORIZED, headers, message).into_response()
        }
    }
}
