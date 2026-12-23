//! The one reply to a request the gateway refuses or fails on its own: it has no
//! JSON or HTML body and is not relayed. It rewrites those, from axum, sign-in and
//! the MCP library alike, so no route sets them. Status and headers stay.

use axum::{Router, middleware::from_fn};

#[cfg(test)]
mod cors_tests;
mod explain_refusal;
mod gateway_error;
#[cfg(test)]
mod oauth_tests;
#[cfg(test)]
mod relayed_tests;
#[cfg(test)]
mod status_tests;
#[cfg(test)]
mod tests;

/// Marks a reply that a proxy route passes on from an upstream service.
#[derive(Clone, Copy)]
pub(crate) struct Relayed;

/// Why the gateway refused, as a fixed label with no request data. It is logged.
#[derive(Clone, Copy)]
pub(crate) struct RefusalReason(pub(crate) &'static str);

/// An OAuth error reply. It already has its JSON body; a browser gets a page instead.
#[derive(Clone)]
pub(crate) struct OAuthRefusal {
    pub(crate) error: &'static str,
    pub(crate) description: &'static str,
    pub(crate) trace_id: String,
}

/// Wraps every route added to `app` before this call.
pub(crate) fn explain_refusals(app: Router) -> Router {
    app.layer(from_fn(explain_refusal::explain_refusal))
}
