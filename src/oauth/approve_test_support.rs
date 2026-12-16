use axum::http::StatusCode;
use std::{collections::HashMap, sync::Arc};

use axum::{
    body::Body,
    http::{
        HeaderMap, Request,
        header::{COOKIE, SET_COOKIE},
    },
    response::Response,
};

use super::oauth_request_test_support::{
    CLIENT_ID, authorize_uri, get, location, location_query, send,
};
use super::oauth_test_state::oauth_test_state;
use crate::mcp::AppState;

/// Starts the flow as the same browser would. Returns the approval token and the binding cookie.
pub(crate) async fn start(state: &Arc<AppState>, overrides: &[(&str, &str)]) -> (String, String) {
    let response = get(state, &authorize_uri(overrides)).await;
    let token = location_query(&response)["approval"].clone();
    let set = response.headers()[SET_COOKIE].to_str().unwrap();
    (token, set.split(';').next().unwrap().to_owned())
}

/// Calls /oauth/approve with the given query string and an optional cookie header.
pub(crate) async fn approve(state: &Arc<AppState>, query: &str, cookie: Option<&str>) -> Response {
    let mut request = Request::get(format!("http://gateway.test/oauth/approve?{query}"));
    if let Some(cookie) = cookie {
        request = request.header(COOKIE, cookie);
    }
    send(state, request.body(Body::empty()).unwrap()).await
}

pub(crate) fn auth0_query(headers: &HeaderMap) -> HashMap<String, String> {
    location(headers).query_pairs().into_owned().collect()
}

#[tokio::test]
async fn an_approval_is_single_use() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[]).await;
    let query = format!("approval={token}&decision=approve&preset=limited");

    let first = approve(&state, &query, Some(&cookie)).await;
    let second = approve(&state, &query, Some(&cookie)).await;

    assert_eq!(first.status(), StatusCode::FOUND);
    assert_eq!(second.status(), StatusCode::FOUND);
    assert!(
        location(second.headers())
            .query_pairs()
            .any(|(key, value)| key == "error" && value == "request_expired")
    );
}
