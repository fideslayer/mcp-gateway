use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

use super::MAX_REQUEST_BODY_BYTES;

/// Every refusal of the JSON-RPC guard. Each variant has one JSON-RPC code and one HTTP status.
#[derive(Debug, thiserror::Error)]
pub(crate) enum RequestRefusal {
    #[error(
        "request body is larger than the {} MiB limit for the whole request; send a smaller request; base64 file content is about one third larger than the file",
        MAX_REQUEST_BODY_BYTES / (1024 * 1024)
    )]
    BodyTooLarge,
    #[error("the request body could not be read; send the request again")]
    BodyUnreadable(#[source] axum::Error),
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
}

impl IntoResponse for RequestRefusal {
    fn into_response(self) -> Response {
        let source = std::error::Error::source(&self);
        let cause = std::iter::successors(source, |error| error.source())
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(": ");
        tracing::warn!(code = self.code(), cause = %cause, error = %self, "rejected mcp request");
        let body = json!({
            "jsonrpc": "2.0",
            "id": self.id(),
            "error": { "code": self.code(), "message": self.to_string() },
        });
        (self.status(), Json(body)).into_response()
    }
}
