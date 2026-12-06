use axum::{
    http::{StatusCode, header::LOCATION},
    response::{IntoResponse, Response},
};

pub(super) fn found_redirect(location: &str) -> Response {
    (StatusCode::FOUND, [(LOCATION, location.to_owned())]).into_response()
}
