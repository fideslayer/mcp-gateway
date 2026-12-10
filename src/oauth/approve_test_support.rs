use std::{collections::HashMap, sync::Arc};

use axum::{
    body::Body,
    http::{
        HeaderMap, Request,
        header::{COOKIE, SET_COOKIE},
    },
    response::Response,
};

use super::oauth_request_test_support::{authorize_uri, get, location, location_query, send};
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
