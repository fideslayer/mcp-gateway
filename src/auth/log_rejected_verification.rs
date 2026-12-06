/// Logs which hop answered a rejected verify call. Never logs the token, the key or the body.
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
    tracing::warn!(
        status = response.status().as_u16(),
        location = %location,
        server = %header("server"),
        via = %header("via"),
        auth_service_host = response.url().host_str().unwrap_or("-"),
        "auth service rejected token verification"
    );
}
