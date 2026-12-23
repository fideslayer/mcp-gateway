/// The causes the MCP library and axum write as plain text. Each row is the start
/// of their text and our fixed words for it. Their text can hold request data, so
/// it is only matched, never passed on.
const CAUSES: [(&str, &str); 13] = [
    (
        "Bad Request: Unsupported MCP-Protocol-Version",
        "The MCP-Protocol-Version header names a version this gateway does not support. \
         Use a supported version, such as 2025-11-25.",
    ),
    (
        "Bad Request: Invalid MCP-Protocol-Version",
        "The MCP-Protocol-Version header is not readable. Send a version such as 2025-11-25.",
    ),
    (
        "Bad Request: Invalid Host header",
        "The Host header is not valid. Connect with the gateway's published address.",
    ),
    (
        "Bad Request: missing Host header",
        "The Host header is missing. Connect with the gateway's published address.",
    ),
    (
        "Forbidden: Host header",
        "The gateway does not take requests for this host. \
         Connect with the gateway's published address.",
    ),
    ("Forbidden: Invalid Origin", ORIGIN),
    ("Forbidden: Origin header", ORIGIN),
    (
        "Bad Request: duplicate",
        "A header is sent twice. Send it once.",
    ),
    ("Bad Request: Session ID", SESSION),
    ("Not Found: Session not found", SESSION),
    (
        "Unsupported Media Type: Content-Type must be application/json",
        "The gateway cannot read this content type. Set Content-Type to application/json.",
    ),
    (
        "Failed to deserialize query string",
        "A value in the address query is missing or not valid. Check it and send it again.",
    ),
    (
        "Failed to deserialize form",
        "The form is missing a value or has one that is not valid. Check it and send it again.",
    ),
];
const ORIGIN: &str = "The gateway does not take requests from this origin. \
                      Connect from an allowed app.";
const SESSION: &str = "The MCP session is missing or has ended. Connect again from your app.";

pub(in crate::error_reply) fn library_cause(body: &[u8]) -> Option<&'static str> {
    CAUSES
        .iter()
        .find(|(start, _)| body.starts_with(start.as_bytes()))
        .map(|(_, words)| *words)
}
