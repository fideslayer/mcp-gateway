use axum::{
    Json,
    extract::rejection::BytesRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

use super::MAX_REQUEST_BODY_BYTES;

/// Every refusal of the JSON-RPC guard. Each variant has one JSON-RPC code and one HTTP status.
#[derive(Debug, thiserror::Error)]
pub(crate) enum RequestRefusal {
    #[error(
        "request body is too large: the whole request is at most {} MiB, so a file of about {} MiB (base64 adds one third); send a smaller request",
        MAX_REQUEST_BODY_BYTES / (1024 * 1024),
        MAX_REQUEST_BODY_BYTES / (1024 * 1024) * 3 / 4
    )]
    BodyTooLarge,
    #[error(
        "the connection closed or failed before the whole request arrived; send the request again"
    )]
    BodyUnreadable(#[source] BytesRejection),
    #[error("Parse error")]
    NotJson(#[source] serde_json::Error),
    #[error("Invalid Request: jsonrpc must be \"2.0\"")]
    NotJsonRpc2 { id: Value },
}

impl RequestRefusal {
    fn code(&self) -> i64 {
        match self {
            Self::BodyTooLarge => -32010,
            Self::BodyUnreadable(_) => -32011,
            Self::NotJson(_) => -32700,
            Self::NotJsonRpc2 { .. } => -32600,
        }
    }

    fn status(&self) -> StatusCode {
        match self {
            Self::BodyTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::BodyUnreadable(_) | Self::NotJson(_) | Self::NotJsonRpc2 { .. } => {
                StatusCode::BAD_REQUEST
            }
        }
    }

    // The id is null unless the body was JSON with a usable id.
    fn id(&self) -> Value {
        match self {
            Self::NotJsonRpc2 { id } => id.clone(),
            _ => Value::Null,
        }
    }

    /// Answers the refusal; a trace code, when there is one, goes into the text and into `data`.
    pub(crate) fn into_response_for(self, trace_code: Option<String>) -> Response {
        let source = std::error::Error::source(&self);
        let cause = std::iter::successors(source, |error| error.source())
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(": ");
        let trace = trace_code.as_deref().unwrap_or("-");
        tracing::warn!(
            code = self.code(),
            cause = %cause,
            error = %self,
            trace_code = %trace,
            "rejected mcp request"
        );
        let mut error = json!({ "code": self.code(), "message": self.to_string() });
        if let Some(code) = trace_code {
            error["message"] = format!("{self}; trace code {code}").into();
            error["data"] = json!({ "trace_code": code });
        }
        let body = json!({ "jsonrpc": "2.0", "id": self.id(), "error": error });
        (self.status(), Json(body)).into_response()
    }
}
