use reqwest::Url;

/// The issuer host for logs. Never the full URL, which can carry a query.
pub(in crate::oauth::discovery) fn issuer_host_for_log(issuer: &str) -> String {
    Url::parse(issuer)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_else(|| "-".to_owned())
}
