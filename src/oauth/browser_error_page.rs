use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

const TEMPLATE: &str = include_str!("browser_error_page.html");
const SETUP_GUIDE_URL: &str = "https://docs.fideslayer.com/mcp-account-access/";
const APP_URL: &str = "https://app.fideslayer.com";

/// Swiss error page for a browser on a gateway route. Inputs are fixed strings, never request data.
fn browser_error_page(
    status_label: &'static str,
    title: &'static str,
    body: &'static str,
    action: &str,
) -> Response {
    let html = TEMPLATE
        .replace("{{status}}", status_label)
        .replace("{{title}}", title)
        .replace("{{body}}", body)
        .replace("{{action}}", action);
    (StatusCode::BAD_REQUEST, Html(html)).into_response()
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

/// Unknown, reused or expired state at the callback: there is no client to redirect to.
pub(super) fn expired_request_page() -> Response {
    browser_error_page(
        "Link expired",
        "This request expired",
        "Nothing was shared. Start again from the app: in Claude Code, run /mcp.",
        &format!(r#"<p class="action"><a href="{APP_URL}">Open FidesLayer</a></p>"#),
    )
}
