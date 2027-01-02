use super::document::redirect_uris_for;

const CLIENT_ID: &str = "https://app.example.com/client.json";

#[test]
fn returns_the_redirect_uris_of_a_matching_document() {
    let body = format!(
        r#"{{"client_id":"{CLIENT_ID}","client_name":"App","redirect_uris":["http://127.0.0.1:4321/callback"]}}"#
    );
    assert_eq!(
        redirect_uris_for(CLIENT_ID, body.as_bytes()),
        Some(vec!["http://127.0.0.1:4321/callback".to_owned()])
    );
}

#[test]
fn rejects_a_document_for_another_client_id() {
    let body = br#"{"client_id":"https://other.example.com/client.json","redirect_uris":["http://localhost/cb"]}"#;
    assert_eq!(redirect_uris_for(CLIENT_ID, body), None);
}

#[test]
fn rejects_missing_empty_or_malformed_redirect_uris() {
    for body in [
        r#"{"client_id":"https://app.example.com/client.json"}"#,
        r#"{"client_id":"https://app.example.com/client.json","redirect_uris":[]}"#,
        r#"{"client_id":"https://app.example.com/client.json","redirect_uris":[1]}"#,
        "not json",
    ] {
        assert_eq!(
            redirect_uris_for(CLIENT_ID, body.as_bytes()),
            None,
            "{body}"
        );
    }
}
