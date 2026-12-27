use axum::{
    Json,
    body::to_bytes,
    extract::Request,
    http::{StatusCode, header, response::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tracing::{error, info, warn};

use super::gateway_error::{ErrorResponse, GatewayError, library_cause, page};
use super::{OAuthRefusal, RefusalReason, Relayed};
use crate::request_trace_code::{request_trace_code, trace_code_or_random};

const MAX_LIBRARY_TEXT_BYTES: usize = 4096;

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
        log_refusal(status, &oauth.trace_id, oauth.error.code(), false);
        if !wants_page {
            return response;
        }
        let text = oauth.error.page_description();
        let page = page(status, "Approve agent access", text);
        let page = page.html(&oauth.trace_id).into_response();
        return replace_body(&response.into_parts().0, page);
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
    let reason = response.extensions().get::<RefusalReason>().copied();
    let refused = GatewayError::of(status, &method, reason)
        .filter(|_| !has_own_body && response.extensions().get::<Relayed>().is_none());
    let Some(refused) = refused else {
        return response;
    };
    let (parts, body) = response.into_parts();
    // Library texts are short. An unreadable or long one keeps the status message.
    let trace_id = trace_code_or_random(trace_code);
    let text = to_bytes(body, MAX_LIBRARY_TEXT_BYTES).await;
    let text = text.unwrap_or_else(|error| {
        warn!(trace_code = %trace_id, %error, "refusal cause not read");
        Default::default()
    });
    let cause = library_cause(&text);
    // An unlisted text can hold request data, so the log only says there was one.
    let unlisted = (!text.is_empty()).then_some("unlisted library cause");
    let known = reason
        .map(RefusalReason::label)
        .or(cause.map(|cause| cause.api));
    let label = known.or(unlisted).unwrap_or("-");
    log_refusal(status, &trace_id, label, refused.is_routine());
    let explained = if wants_page {
        let words = cause.map_or_else(|| refused.page_message(), |cause| cause.page);
        let page = page(status, "MCP gateway", words);
        page.html(&trace_id).into_response()
    } else {
        let error = cause.map_or_else(|| refused.message(), |cause| cause.api.to_owned());
        Json(ErrorResponse { error, trace_id }).into_response()
    };
    replace_body(&parts, explained)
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
fn replace_body(original: &Parts, mut explained: Response) -> Response {
    *explained.status_mut() = original.status;
    for (name, value) in &original.headers {
        if name != header::CONTENT_TYPE && name != header::CONTENT_LENGTH {
            explained.headers_mut().append(name, value.clone());
        }
    }
    explained
}
