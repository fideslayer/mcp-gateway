use reqwest::Url;

/// A client_id that names a Client ID Metadata Document: an HTTPS URL on a host name with a dot
/// (no IP literal, no localhost), with no explicit port, userinfo or fragment.
pub(in crate::oauth::client_metadata) fn is_metadata_document_url(value: &str) -> bool {
    let Ok(url) = Url::parse(value) else {
        return false;
    };
    let Some(domain) = url.domain() else {
        return false;
    };
    url.scheme() == "https"
        && domain.contains('.')
        && domain != "localhost"
        && !domain.ends_with(".localhost")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
}
