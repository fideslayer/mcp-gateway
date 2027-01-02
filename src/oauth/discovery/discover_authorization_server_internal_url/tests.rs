use std::{sync::Arc, sync::atomic::Ordering};

use super::discover_authorization_server::discover;
use super::fake_idp_test_support::{fake_idp, openid_configuration};
use crate::oauth::oauth_test_state::{oauth_test_state, use_issuer};

#[tokio::test]
async fn discovery_fetches_from_the_internal_url_and_keeps_the_public_issuer() {
    let idp = fake_idp(openid_configuration).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, "https://issuer.example");
    Arc::make_mut(&mut state)
        .config
        .authorization_server_internal_url = Some(idp.base.clone());

    let discovered = discover(&state).await.unwrap();

    assert_eq!(
        discovered.authorization_endpoint,
        format!("{}/idp-authorize", idp.base)
    );
    assert_eq!(idp.discovery_hits.load(Ordering::SeqCst), 1);
    assert_eq!(state.config.authorization_server, "https://issuer.example");
}
