use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, HeaderValue, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

use super::McpBearerTokenValidator;

pub async fn authenticate_mcp_request(
    State(token_validator): State<Arc<McpBearerTokenValidator>>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    let path = request.uri().path();
    // Guard `/mcp` and every path under it, except the public metadata route.
    let guarded =
        (path == "/mcp" || path.starts_with("/mcp/")) && !path.starts_with("/mcp/.well-known/");
    if !guarded {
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
