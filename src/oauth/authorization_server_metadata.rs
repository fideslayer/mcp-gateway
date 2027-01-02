use std::sync::Arc;

use axum::{Json, extract::State, response::IntoResponse};
use serde_json::json;

use super::gateway_origin::gateway_origin;
use crate::mcp::AppState;

/// RFC 8414 metadata. Every endpoint points at the gateway, never at Auth0.
pub async fn authorization_server_metadata(
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let origin = gateway_origin(&state.config.resource_uri);
    Json(json!({
        "issuer": origin,
        "authorization_endpoint": format!("{origin}/oauth/authorize"),
        "token_endpoint": format!("{origin}/oauth/token"),
        "registration_endpoint": format!("{origin}/register"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "revocation_endpoint": format!("{origin}/oauth/revoke"),
        "revocation_endpoint_auth_methods_supported": ["none"],
        "client_id_metadata_document_supported": true,
    }))
}
