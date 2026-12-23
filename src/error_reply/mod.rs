//! The one reply to a request the gateway refuses on its own: unknown address,
//! wrong method, too large. It rewrites those, from axum and from the MCP
//! library alike, so no route sets them and the CORS preflight stays as it was.

use axum::{
    Json, Router,
    extract::Request,
    http::header,
    middleware::{Next, from_fn},
    response::{IntoResponse, Response},
};
use tracing::{info, warn};

use crate::oauth::ErrorPage;
use crate::request_trace_code::{request_trace_code, trace_code_or_random};

#[cfg(test)]
mod cors_tests;
mod gateway_error;
#[cfg(test)]
mod relayed_tests;
#[cfg(test)]
mod tests;

use gateway_error::GatewayError;

/// Marks a reply that a proxy route passes on from an upstream service.
#[derive(Clone, Copy)]
pub(crate) struct Relayed;

async fn explain_refusal(request: Request, next: Next) -> Response {
    let trace_code = request_trace_code(request.extensions());
    let method = request.method().clone();
    let wants_page = request
        .headers()
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| accept.contains("text/html"));
    let response = next.run(request).await;
    // A reply with a JSON body already says what failed (an MCP JSON-RPC error),
    // and a relayed upstream reply is not ours to rewrite.
    let has_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/json"));
    let refused = GatewayError::of(response.status(), &method)
        .filter(|_| !has_json && response.extensions().get::<Relayed>().is_none());
    let Some(refused) = refused else {
        return response;
    };
    let reply = refused.response(trace_code_or_random(trace_code));
    let status = response.status().as_u16();
    if refused.is_routine() {
        info!(trace_code = %reply.trace_id, status, "request refused");
    } else {
        warn!(trace_code = %reply.trace_id, status, "request refused");
    }
    let mut explained = if wants_page {
        let page = ErrorPage {
            section: "MCP gateway",
            status_label: "Request refused",
            title: "Lost bee",
            body: refused.page_message(),
            action: r#"<p class="action"><a href="/">Go to the FidesLayer MCP home page</a></p>"#,
        };
        page.html(&reply.trace_id).into_response()
    } else {
        Json(reply).into_response()
    };
    *explained.status_mut() = response.status();
    // Keep the route's own headers, such as CORS, so a browser client can read the reply.
    for (name, value) in response.headers() {
        if name != header::CONTENT_TYPE && name != header::CONTENT_LENGTH {
            explained.headers_mut().append(name, value.clone());
        }
    }
    explained
}

/// Wraps every route added to `app` before this call.
pub(crate) fn explain_refusals(app: Router) -> Router {
    app.layer(from_fn(explain_refusal))
}
