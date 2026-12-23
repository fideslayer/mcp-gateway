use super::McpBearerTokenValidator;

/// One field list for both levels: `$level` is `error` or `warn`.
macro_rules! log_verify_rejection {
    ($level:ident, $response:ident, $location:ident, $server:ident, $via:ident) => {
        tracing::$level!(
            call = "verify",
            status = $response.status().as_u16(),
            location = %$location,
            server = %$server,
            via = %$via,
            auth_service_host = $response.url().host_str().unwrap_or("-"),
            "auth service rejected token verification"
        )
    };
}

impl McpBearerTokenValidator {
    /// Level rule for Auth Service calls: 401 and 403 are refusals (warnings); other failures are errors.
    /// The status alone cannot tell a refused caller from a refused Gateway service key.
    pub(crate) fn is_refusal(status: u16) -> bool {
        matches!(status, 401 | 403)
    }

    /// Logs a failed Auth Service call. Never logs the token, the key, the URL query or the body.
    pub(crate) fn log_auth_call_failure(
        call: &'static str,
        reason: Option<&str>,
        status: Option<u16>,
    ) {
        if status.is_some_and(Self::is_refusal) {
            tracing::warn!(call, reason, status, "auth service call failed");
        } else {
            tracing::error!(call, reason, status, "auth service call failed");
        }
    }
}

/// Logs which hop answered a rejected verify call. Never logs the token, the key or the body.
/// Uses the same refusal rule as `log_auth_call_failure`.
pub(super) fn log_rejected_verification(response: &reqwest::Response) {
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("-")
            .to_owned()
    };
    // Resolve against the request URL, then drop the query so no secret leaks.
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| response.url().join(value).ok())
        .map(|url| {
            format!(
                "{}://{}{}",
                url.scheme(),
                url.host_str().unwrap_or("-"),
                url.path()
            )
        })
        .unwrap_or_else(|| "-".to_owned());
    let server = header("server");
    let via = header("via");
    if McpBearerTokenValidator::is_refusal(response.status().as_u16()) {
        log_verify_rejection!(warn, response, location, server, via);
    } else {
        log_verify_rejection!(error, response, location, server, via);
    }
}
