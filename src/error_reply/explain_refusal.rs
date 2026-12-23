use axum::{
    Json,
    extract::Request,
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tracing::{error, info, warn};

use super::gateway_error::{GatewayError, page};
use super::{OAuthRefusal, RefusalReason, Relayed};
use crate::request_trace_code::{request_trace_code, trace_code_or_random};

pub(super) async fn explain_refusal(request: Request, next: Next) -> Response {
    let trace_code = request_trace_code(request.extensions());
    let method = request.method().clone();
    let wants_page = request
        .headers()
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| accept.contains("text/html"));
    let response = next.run(request).await;
    let status = response.status();
    if let Some(oauth) = response.extensions().get::<OAuthRefusal>().cloned() {
        log_refusal(status, &oauth.trace_id, oauth.error, false);
        if !wants_page {
            return response;
        }
        let page = page(status, "Approve agent access", oauth.description);
        return replace_body(&response, page.html(&oauth.trace_id).into_response());
    }
    // A reply with a JSON or HTML body already says what failed (an MCP JSON-RPC
    // error, an error page), and a relayed upstream reply is not ours to rewrite.
    let has_own_body = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value.starts_with("application/json") || value.starts_with("text/html")
        });
    let reason = response.extensions().get::<RefusalReason>().map(|r| r.0);
    let refused = GatewayError::of(status, &method, reason)
        .filter(|_| !has_own_body && response.extensions().get::<Relayed>().is_none());
    let Some(refused) = refused else {
        return response;
    };
    let reply = refused.response(trace_code_or_random(trace_code));
    log_refusal(
        status,
        &reply.trace_id,
        reason.unwrap_or("-"),
        refused.is_routine(),
    );
    let explained = if wants_page {
        let page = page(status, "MCP gateway", refused.page_message());
        page.html(&reply.trace_id).into_response()
    } else {
        Json(reply).into_response()
    };
    replace_body(&response, explained)
}

fn log_refusal(status: StatusCode, trace_code: &str, reason: &str, routine: bool) {
    let code = status.as_u16();
    if routine {
        info!(trace_code = %trace_code, status = code, reason, "request refused");
    } else if status.is_server_error() {
        error!(trace_code = %trace_code, status = code, reason, "request failed");
    } else {
        warn!(trace_code = %trace_code, status = code, reason, "request refused");
    }
}

/// Keeps the status and the route's own headers, such as CORS and `WWW-Authenticate`.
fn replace_body(original: &Response, mut explained: Response) -> Response {
    *explained.status_mut() = original.status();
    for (name, value) in original.headers() {
        if name != header::CONTENT_TYPE && name != header::CONTENT_LENGTH {
            explained.headers_mut().append(name, value.clone());
        }
    }
    explained
}
