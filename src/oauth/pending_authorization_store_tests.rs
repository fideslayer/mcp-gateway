use std::time::{Duration, Instant};

use super::pending_authorization_store::{
    MAX_PENDING_AUTHORIZATIONS, PendingAuthorization, PendingAuthorizationStore,
};

fn pending() -> PendingAuthorization {
    PendingAuthorization {
        client_redirect_uri: "http://localhost:51234/callback".into(),
        client_state: Some("client-state".into()),
    }
}

#[test]
fn entry_is_returned_once_before_the_ttl() {
    let store = PendingAuthorizationStore::default();
    store.insert("gateway-state".into(), pending());

    let found = store.take("gateway-state").unwrap();
    assert_eq!(found.client_redirect_uri, "http://localhost:51234/callback");
    assert_eq!(found.client_state.as_deref(), Some("client-state"));
    assert!(store.take("gateway-state").is_none());
}

#[test]
fn entry_expires_after_the_ttl() {
    let store = PendingAuthorizationStore::with_ttl(Duration::from_secs(600));
    let created = Instant::now();
    store.insert_at("gateway-state".into(), pending(), created);

    assert!(
        store
            .take_at("gateway-state", created + Duration::from_secs(600))
            .is_none()
    );
}

#[test]
fn entry_is_still_valid_just_before_the_ttl() {
    let store = PendingAuthorizationStore::with_ttl(Duration::from_secs(600));
    let created = Instant::now();
    store.insert_at("gateway-state".into(), pending(), created);

    assert!(
        store
            .take_at("gateway-state", created + Duration::from_secs(599))
            .is_some()
    );
}

#[test]
fn unknown_state_is_not_found() {
    assert!(
        PendingAuthorizationStore::default()
            .take("missing")
            .is_none()
    );
}

#[test]
fn insert_is_refused_at_the_cap_until_an_entry_is_taken() {
    let store = PendingAuthorizationStore::default();
    for index in 0..MAX_PENDING_AUTHORIZATIONS {
        assert!(store.insert(format!("state-{index}"), pending()));
    }
    assert!(!store.insert("one-more".into(), pending()));

    assert!(store.take("state-0").is_some());
    assert!(store.insert("one-more".into(), pending()));
}
