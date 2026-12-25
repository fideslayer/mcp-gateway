use crate::auth_service_outage::{AuthServiceOutage, trace_code};

/// Logs which hop answered a verify call that gave no principal: one line, for a refusal or an
/// outage. Warns on a refusal and errors on an outage. Never logs the token, the key or the body.
pub(super) fn log_unusable_verification(response: &reqwest::Response, refused: bool) {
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
    let status = response.status().as_u16();
    let server = header("server");
    let via = header("via");
    let host = response.url().host_str().unwrap_or("-");
    if refused {
        tracing::warn!(
            call = "verify",
            status,
            location = %location,
            server = %server,
            via = %via,
            auth_service_host = host,
            "auth service rejected token verification"
        );
    } else {
        let trace_code = trace_code(&tracing::Span::current()).map(tracing::field::display);
        tracing::error!(
            call = "verify",
            cause = ?AuthServiceOutage::Status(status),
            status,
            trace_code,
            location = %location,
            server = %server,
            via = %via,
            auth_service_host = host,
            "auth service unavailable"
        );
    }
}
