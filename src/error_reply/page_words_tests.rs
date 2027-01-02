use std::collections::HashSet;

use axum::http::Request;

use super::OAuthError;
use super::browser_tests::{library_app, page_of};
use super::gateway_error::{CAUSES, GatewayError, SignInFailure};
use super::tests::app;

/// Words that ask a browser user for what they cannot do.
const ASKS: [&str; 6] = [
    "header",
    "body",
    "Content-Type",
    "query",
    "Set ",
    "send it again",
];

fn assert_suits_a_browser(words: &str) {
    for ask in ASKS {
        assert!(!words.contains(ask), "{ask}: {words}");
    }
}

#[tokio::test]
async fn every_library_cause_has_its_own_words_on_the_page() {
    for (text, _, words) in CAUSES {
        assert_suits_a_browser(words);

        let body = page_of(library_app(text), Request::get("/mcp")).await;

        assert!(body.contains(words), "{text}: {body}");
    }
    // The two Origin texts are one cause.
    let distinct: HashSet<_> = CAUSES.iter().map(|(.., words)| words).collect();
    assert_eq!(distinct.len(), CAUSES.len() - 1);
}

#[test]
fn every_oauth_error_has_its_own_words_on_the_page() {
    use OAuthError as E;
    let all = [
        E::NotConfigured,
        E::InvalidRequest,
        E::NotAForm,
        E::TooLarge,
        E::InvalidClientMetadata,
        E::InvalidRedirectUri,
        E::ServerError,
        E::TemporarilyUnavailable,
    ];
    let words = all.map(OAuthError::page_description);
    words.into_iter().for_each(assert_suits_a_browser);
    assert_eq!(HashSet::from(words).len(), all.len());
}

#[test]
fn every_gateway_refusal_has_words_that_suit_a_browser() {
    use GatewayError as E;
    use SignInFailure as F;
    let kinds = [
        E::BadRequest,
        E::Forbidden,
        E::UnknownAddress,
        E::WrongMethod("GET"),
        E::NotAcceptable,
        E::TooLarge,
        E::UnsupportedType,
        E::OtherRefusal,
        E::ServerFault,
    ];
    let words = kinds.map(GatewayError::page_message);
    words.into_iter().for_each(assert_suits_a_browser);
    assert_eq!(HashSet::from(words).len(), kinds.len());
    for failure in [
        None,
        Some(F::MissingBearerToken),
        Some(F::TokenRejected),
        Some(F::AuthServiceUnavailable { retry_after: 5 }),
        Some(F::TokenSubjectMissing),
        Some(F::RequiredScopeMissing),
        Some(F::WorkspaceAccessDenied),
    ] {
        assert_suits_a_browser(E::NotSignedIn(failure).page_message());
    }
}

#[tokio::test]
async fn a_bad_query_on_the_callback_says_what_was_wrong() {
    let request = Request::get("/oauth/callback?state=a&state=b");

    let body = page_of(app(), request).await;

    assert!(
        body.contains("A value in the address of this page"),
        "{body}"
    );
    assert!(!body.contains("state"), "{body}");
}
