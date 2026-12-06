use super::{encode_form::encode_form, token_form_fields::token_form_fields};

fn pairs(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn authorization_code_form_uses_the_configured_client_and_gateway_callback() {
    let form = token_form_fields(
        pairs(&[
            ("grant_type", "authorization_code"),
            ("code", "auth-code"),
            ("redirect_uri", "http://localhost:51234/callback"),
            ("client_id", "client-sent-by-mcp-client"),
            ("code_verifier", "verifier-value"),
        ]),
        "shared-public-client",
        "https://mcp.example/oauth/callback",
    );

    assert_eq!(
        form,
        pairs(&[
            ("grant_type", "authorization_code"),
            ("code", "auth-code"),
            ("code_verifier", "verifier-value"),
            ("client_id", "shared-public-client"),
            ("redirect_uri", "https://mcp.example/oauth/callback"),
        ])
    );
}

#[test]
fn refresh_form_keeps_its_fields_and_only_swaps_the_client() {
    let form = token_form_fields(
        pairs(&[("grant_type", "refresh_token"), ("refresh_token", "rt")]),
        "shared-public-client",
        "https://mcp.example/oauth/callback",
    );

    assert_eq!(
        form,
        pairs(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", "rt"),
            ("client_id", "shared-public-client"),
        ])
    );
}

#[test]
fn encoded_form_round_trips_the_verifier_unchanged() {
    let encoded = encode_form(&pairs(&[
        ("code_verifier", "a+b/c=d"),
        ("redirect_uri", "http://localhost:1/x"),
    ]));

    let decoded: Vec<(String, String)> = reqwest::Url::parse(&format!("http://x/?{encoded}"))
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect();
    assert_eq!(
        decoded,
        pairs(&[
            ("code_verifier", "a+b/c=d"),
            ("redirect_uri", "http://localhost:1/x")
        ])
    );
}
