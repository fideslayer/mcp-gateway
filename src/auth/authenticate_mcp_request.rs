use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, HeaderValue, Method, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::McpBearerTokenValidator;
use crate::request_trace_code::{request_trace_code, with_trace_code};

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
        Err(message) => {
            // The reason is a fixed, credential-free label; never log the token.
            let trace_code = request_trace_code(request.extensions());
            tracing::warn!(
                reason = message,
                trace_code = %trace_code.as_deref().unwrap_or("-"),
                "mcp bearer token rejected"
            );
            let mut headers = HeaderMap::new();
            let challenge = format!(
                "Bearer resource_metadata=\"{}\"",
                token_validator.metadata_url
            );
            if let Ok(value) = HeaderValue::from_str(&challenge) {
                headers.insert("www-authenticate", value);
            }
            let body = with_trace_code(message, trace_code.as_deref());
            (StatusCode::UNAUTHORIZED, headers, body).into_response()
        }
    }
}
