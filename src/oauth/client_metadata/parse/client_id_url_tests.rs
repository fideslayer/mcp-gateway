use super::client_id_url::is_metadata_document_url;

#[test]
fn accepts_an_https_url_on_a_dotted_host_name() {
    assert!(is_metadata_document_url(
        "https://app.example.com/oauth/client.json"
    ));
}

#[test]
fn rejects_urls_that_are_not_public_https_host_names() {
    for value in [
        "http://app.example.com/client.json",
        "https://localhost/client.json",
        "https://app.localhost/client.json",
        "https://127.0.0.1/client.json",
        "https://[::1]/client.json",
        "https://intranet/client.json",
        "https://app.example.com:8443/client.json",
        "https://user@app.example.com/client.json",
        "https://app.example.com/client.json#fragment",
        "shared-public-client",
    ] {
        assert!(!is_metadata_document_url(value), "{value}");
    }
}
