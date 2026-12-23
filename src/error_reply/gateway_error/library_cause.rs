/// The words for a cause: for an API client and for the browser page.
#[derive(Clone, Copy)]
pub(in crate::error_reply) struct LibraryCause {
    pub(in crate::error_reply) api: &'static str,
    pub(in crate::error_reply) page: &'static str,
}

/// The causes the MCP library and axum write as plain text. Each row is the start
/// of their text, our words for an API client and our words for a browser user,
/// who cannot change a header or a body. Their text can hold request data, so
/// it is only matched, never passed on.
pub(in crate::error_reply) const CAUSES: [(&str, &str, &str); 10] = [
    (
        "Bad Request: Unsupported MCP-Protocol-Version",
        "The MCP-Protocol-Version header names a version this gateway does not support. \
         Use a supported version, such as 2025-11-25.",
        "Your app speaks an MCP version this gateway does not support. \
         Update the app, then connect again.",
    ),
    (
        "Bad Request: Invalid MCP-Protocol-Version",
        "The MCP-Protocol-Version header is not readable. Send a version such as 2025-11-25.",
        "The gateway could not read which MCP version your app speaks. \
         Update the app, then connect again.",
    ),
    (
        "Bad Request: Invalid Host header",
        "The Host header is not valid. Connect with the gateway's published address.",
        "The host name in this address is not valid. Use the gateway's published address.",
    ),
    (
        "Bad Request: missing Host header",
        "The Host header is missing. Connect with the gateway's published address.",
        "The request did not name a host. Use the gateway's published address.",
    ),
    (
        "Forbidden: Host header",
        "The gateway does not take requests for this host. \
         Connect with the gateway's published address.",
        "The gateway does not take requests for this host name. \
         Use the gateway's published address.",
    ),
    ("Forbidden: Invalid Origin", ORIGIN, PAGE_ORIGIN),
    ("Forbidden: Origin header", ORIGIN, PAGE_ORIGIN),
    (
        "Bad Request: duplicate",
        "A header is sent twice. Send it once.",
        "Your app repeated a detail that is allowed only once. Connect again from the app.",
    ),
    (
        "Unsupported Media Type: Content-Type must be application/json",
        "The gateway cannot read this content type. Set Content-Type to application/json.",
        "Your app sent data in a format the gateway cannot read. Connect again from the app.",
    ),
    (
        "Failed to deserialize query string",
        "A value in the address query is missing or not valid. Check it and send it again.",
        "A value in the address of this page is missing, repeated or not valid. \
         Connect again from the app.",
    ),
];
const ORIGIN: &str = "The gateway does not take requests from this origin. \
                      Connect from an allowed app.";
const PAGE_ORIGIN: &str = "The gateway does not take requests from the site that sent you here. \
                           Connect from an allowed app.";

pub(in crate::error_reply) fn library_cause(body: &[u8]) -> Option<LibraryCause> {
    CAUSES
        .iter()
        .find(|(start, ..)| body.starts_with(start.as_bytes()))
        .map(|&(_, api, page)| LibraryCause { api, page })
}
