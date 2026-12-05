use std::{collections::HashMap, sync::Arc};

use axum::{
    body::{Body, to_bytes},
    http::{HeaderMap, Request, header::LOCATION},
    response::Response,
};
use reqwest::Url;
use tower::ServiceExt;

use super::oauth_routes;
use crate::mcp::AppState;

pub(crate) const CLIENT_ID: &str = "shared-public-client";
pub(crate) const CLIENT_REDIRECT: &str = "http://localhost:51234/callback";

pub(crate) fn authorize_uri(overrides: &[(&str, &str)]) -> String {
    let mut params: HashMap<&str, &str> = HashMap::from([
        ("client_id", CLIENT_ID),
        ("redirect_uri", CLIENT_REDIRECT),
        ("response_type", "code"),
        ("state", "client-state"),
        ("code_challenge", "client-challenge"),
        ("code_challenge_method", "S256"),
    ]);
    params.extend(overrides.iter().copied());
    let mut url = Url::parse("http://gateway.test/oauth/authorize").unwrap();
    url.query_pairs_mut().extend_pairs(params);
    url.to_string()
}

pub(crate) async fn send(state: &Arc<AppState>, request: Request<Body>) -> Response {
    oauth_routes()
        .with_state(state.clone())
        .oneshot(request)
        .await
        .unwrap()
}

pub(crate) async fn get(state: &Arc<AppState>, uri: &str) -> Response {
    send(state, Request::get(uri).body(Body::empty()).unwrap()).await
}

pub(crate) async fn body_text(response: Response) -> String {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}

pub(crate) fn location(headers: &HeaderMap) -> Url {
    Url::parse(headers[LOCATION].to_str().unwrap()).unwrap()
}

pub(crate) fn location_query(response: &Response) -> HashMap<String, String> {
    location(response.headers())
        .query_pairs()
        .into_owned()
        .collect()
}
