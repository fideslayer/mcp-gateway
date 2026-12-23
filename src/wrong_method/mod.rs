//! The one reply to a wrong request method, for every route of the gateway.
//!
//! It rewrites each 405, from axum and from the MCP library alike, so no route
//! sets it for itself and the CORS preflight stays as it was.

use axum::{
    Json, Router,
    extract::Request,
    http::{Method, StatusCode, header},
    middleware::{Next, from_fn},
    response::{Html, IntoResponse, Response},
};
use opentelemetry::trace::TraceId;
use serde::Serialize;
use tracing::{debug, warn};

use crate::gateway_request_trace::GatewayRequestSpan;

#[cfg(test)]
mod tests;
mod trace_code;

/// The Registry's error body shape. axum adds `Allow` after this layer.
#[derive(Serialize)]
struct WrongMethod {
    error: String,
    trace_id: String,
}

impl WrongMethod {
    fn new(method: &str, span: Option<&GatewayRequestSpan>) -> Self {
        let error = format!(
            "This address does not take {method} requests. \
             Check the request method and send it again."
        );
        // A random code when there is no trace, so the log line can still be found.
        let trace_id = span
            .and_then(GatewayRequestSpan::trace_code)
            .unwrap_or_else(|| TraceId::from(rand::random::<u128>()).to_string());
        Self { error, trace_id }
    }

    fn page(&self) -> String {
        include_str!("page.html")
            .replace("{error}", &self.error)
            .replace("{trace_id}", &self.trace_id)
    }
}

async fn explain_wrong_method(request: Request, next: Next) -> Response {
    let span = request.extensions().get::<GatewayRequestSpan>().cloned();
    // Only the standard names reach the page: an extension method is free text.
    let method = [
        Method::GET,
        Method::HEAD,
        Method::POST,
        Method::PUT,
        Method::PATCH,
        Method::DELETE,
        Method::OPTIONS,
    ]
    .into_iter()
    .find(|known| known == request.method());
    let method = method.as_ref().map_or("such", Method::as_str).to_owned();
    let wants_page = request
        .headers()
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| accept.contains("text/html"));
    let response = next.run(request).await;
    if response.status() != StatusCode::METHOD_NOT_ALLOWED {
        return response;
    }
    let reply = WrongMethod::new(&method, span.as_ref());
    // Clients probe with GET for a stream that a stateless server does not have.
    if method == "GET" {
        debug!(trace_code = %reply.trace_id, "method not allowed");
    } else {
        warn!(trace_code = %reply.trace_id, %method, "method not allowed");
    }
    let mut explained = if wants_page {
        Html(reply.page()).into_response()
    } else {
        Json(reply).into_response()
    };
    *explained.status_mut() = StatusCode::METHOD_NOT_ALLOWED;
    // Keep the route's own headers, such as CORS, so a browser client can read the reply.
    for (name, value) in response.headers() {
        if name != header::CONTENT_TYPE && name != header::CONTENT_LENGTH {
            explained.headers_mut().append(name, value.clone());
        }
    }
    explained
}

/// Wraps every route added to `app` before this call.
pub(crate) fn explain_wrong_methods(app: Router) -> Router {
    app.layer(from_fn(explain_wrong_method))
}
