//! The one reply to a wrong request method, for every route of the gateway.
//!
//! It rewrites each 405, from axum and from the MCP library alike, so no route
//! sets it for itself and the CORS preflight stays as it was.

use axum::{
    Json, Router,
    extract::Request,
    http::{StatusCode, header},
    middleware::{Next, from_fn},
    response::{Html, IntoResponse, Response},
};
use opentelemetry::trace::TraceId;
use tracing::{info, warn};

use crate::gateway_request_trace::GatewayRequestSpan;

#[cfg(test)]
mod relayed_tests;
mod reply;
#[cfg(test)]
mod tests;
mod trace_code;

/// Marks a reply that a proxy route passes on from an upstream service.
#[derive(Clone, Copy)]
pub(crate) struct Relayed;

use reply::{ErrorResponse, PAGE_MESSAGE, WrongMethod, known_name};

async fn explain_wrong_method(request: Request, next: Next) -> Response {
    let span = request.extensions().get::<GatewayRequestSpan>().cloned();
    let method = known_name(request.method());
    let wants_page = request
        .headers()
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| accept.contains("text/html"));
    let response = next.run(request).await;
    // A relayed upstream reply is not ours to rewrite.
    if response.status() != StatusCode::METHOD_NOT_ALLOWED
        || response.extensions().get::<Relayed>().is_some()
    {
        return response;
    }
    let trace_id = span
        .as_ref()
        .and_then(GatewayRequestSpan::trace_code)
        .unwrap_or_else(|| TraceId::from(rand::random::<u128>()).to_string());
    let wrong = WrongMethod { method, trace_id };
    let reply = ErrorResponse::from(&wrong);
    // Info for GET: clients probe with it for a stream a stateless server lacks.
    if method == "GET" {
        info!(trace_code = %reply.trace_id, method, "method not allowed");
    } else {
        warn!(trace_code = %reply.trace_id, method, "method not allowed");
    }
    let mut explained = if wants_page {
        let page = include_str!("page.html")
            .replace("{message}", PAGE_MESSAGE)
            .replace("{trace_id}", &reply.trace_id);
        Html(page).into_response()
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
