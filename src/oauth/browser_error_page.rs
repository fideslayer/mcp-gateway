use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use crate::request_trace_code::current_trace_code;

const TEMPLATE: &str = include_str!("browser_error_page.html");
const SETUP_GUIDE_URL: &str = "https://docs.fideslayer.com/mcp-account-access/";
const APP_URL: &str = "https://app.fideslayer.com";

/// The words of one error page. They are fixed strings, never request data.
pub(crate) struct ErrorPage<'a> {
    pub(crate) section: &'static str,
    pub(crate) status_label: &'static str,
    pub(crate) title: &'static str,
    pub(crate) body: &'static str,
    pub(crate) action: &'a str,
}

impl ErrorPage<'_> {
    /// The gateway's one Swiss error page. It also writes to the browser console.
    pub(crate) fn html(&self, trace_code: &str) -> Html<String> {
        Html(
            TEMPLATE
                .replace("{{section}}", self.section)
                .replace("{{status}}", self.status_label)
                .replace("{{title}}", self.title)
                .replace("{{body}}", self.body)
                .replace("{{action}}", self.action)
                .replace("{{trace_code}}", trace_code),
        )
    }
}

fn browser_error_page(
    status_label: &'static str,
    title: &'static str,
    body: &'static str,
    action: &str,
) -> Response {
    let trace_code = current_trace_code();
    tracing::info!(trace_code = %trace_code, status_label, "browser error page shown");
    let page = ErrorPage {
        section: "Approve agent access",
        status_label,
        title,
        body,
        action,
    };
    (StatusCode::BAD_REQUEST, page.html(&trace_code)).into_response()
}

/// The request cannot go back to the app, so the browser gets this page, not a redirect.
pub(super) fn invalid_request_page() -> Response {
    let action = format!(
        r#"<p class="action"><a href="{SETUP_GUIDE_URL}">Read the MCP setup guide</a></p>"#
    );
    browser_error_page(
        "Request not valid",
        "This request cannot be approved",
        "The app sent a request FidesLayer does not accept, so nothing was shared. Connect again from the app. If it repeats, the app is set up wrong.",
        &action,
    )
}

/// The client's metadata document could not be read. The app is not blamed for that.
pub(super) fn client_metadata_page() -> Response {
    let action = format!(
        r#"<p class="action"><a href="{SETUP_GUIDE_URL}">Read the MCP setup guide</a></p>"#
    );
    browser_error_page(
        "Client not checked",
        "This client could not be checked",
        "FidesLayer could not read the client's registration document, so nothing was shared. Try again later.",
        &action,
    )
}

/// Unknown, reused or expired state at the callback: there is no client to redirect to.
pub(super) fn expired_request_page() -> Response {
    browser_error_page(
        "Link expired",
        "This request expired",
        "Nothing was shared. Start again from the app: in Claude Code, run /mcp.",
        &format!(r#"<p class="action"><a href="{APP_URL}">Open FidesLayer</a></p>"#),
    )
}
