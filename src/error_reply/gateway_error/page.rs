use axum::http::StatusCode;

use crate::oauth::ErrorPage;

/// The words of the browser page for a refusal (4xx) or our own fault (5xx).
pub(in crate::error_reply) fn page(
    status: StatusCode,
    section: &'static str,
    body: &'static str,
) -> ErrorPage<'static> {
    let (status_label, title) = if status.is_server_error() {
        ("Our fault", "The hive hiccuped")
    } else {
        ("Request refused", "Lost bee")
    };
    ErrorPage {
        section,
        status_label,
        title,
        body,
        action: r#"<p class="action"><a href="/">Go to the FidesLayer MCP home page</a></p>"#,
    }
}
