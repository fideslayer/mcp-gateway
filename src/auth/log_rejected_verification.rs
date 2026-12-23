/// One field list for both levels: `$level` is `error` or `warn`.
macro_rules! log_rejection {
    ($level:ident, $response:ident, $location:ident, $server:ident, $via:ident) => {
        tracing::$level!(
            status = $response.status().as_u16(),
            location = %$location,
            server = %$server,
            via = %$via,
            auth_service_host = $response.url().host_str().unwrap_or("-"),
            "auth service rejected token verification"
        )
    };
}

/// Logs which hop answered a rejected verify call. Never logs the token, the key or the body.
/// A 5xx is an error; other refusals are warnings.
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
    if response.status().is_server_error() {
        log_rejection!(error, response, location, server, via);
    } else {
        log_rejection!(warn, response, location, server, via);
    }
}
