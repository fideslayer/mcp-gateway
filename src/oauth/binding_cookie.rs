use axum::{
    http::{
        HeaderMap, HeaderValue,
        header::{COOKIE, SET_COOKIE},
    },
    response::Response,
};
use subtle::ConstantTimeEq;

pub(super) const BINDING_COOKIE: &str = "mcp_approval_binding";
/// How long a person has to approve after starting the flow.
pub(super) const APPROVAL_TTL_SECS: u64 = 600;

/// Set on /oauth/authorize and read on /oauth/approve. Path, HttpOnly and SameSite=Lax keep it on this flow.
pub(super) fn binding_cookie(binding: &str) -> HeaderValue {
    let cookie = format!(
        "{BINDING_COOKIE}={binding}; Path=/oauth; HttpOnly; Secure; SameSite=Lax; Max-Age={APPROVAL_TTL_SECS}"
    );
    HeaderValue::from_str(&cookie).unwrap_or(HeaderValue::from_static(""))
}

pub(super) fn with_cleared_binding(mut response: Response) -> Response {
    let cleared =
        format!("{BINDING_COOKIE}=; Path=/oauth; HttpOnly; Secure; SameSite=Lax; Max-Age=0");
    if let Ok(value) = HeaderValue::from_str(&cleared) {
        response.headers_mut().append(SET_COOKIE, value);
    }
    response
}

pub(super) fn binding_from_headers(headers: &HeaderMap) -> Option<String> {
    let prefix = format!("{BINDING_COOKIE}=");
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| pair.trim().strip_prefix(prefix.as_str()))
        .map(str::to_owned)
}

/// Compares the cookie with the expected binding in constant time, so timing does not reveal it.
pub(super) fn binding_matches(headers: &HeaderMap, expected: &str) -> bool {
    binding_from_headers(headers)
        .is_some_and(|cookie| cookie.as_bytes().ct_eq(expected.as_bytes()).into())
}
