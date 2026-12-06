use super::oauth_client_id::from_configured_value;

#[test]
fn unset_client_id_is_not_configured() {
    assert_eq!(from_configured_value(None), None);
}

#[test]
fn blank_client_id_is_treated_as_unset() {
    assert_eq!(from_configured_value(Some(String::new())), None);
    assert_eq!(from_configured_value(Some("  \t ".into())), None);
}

#[test]
fn client_id_is_trimmed() {
    assert_eq!(
        from_configured_value(Some(" shared-public-client \n".into())),
        Some("shared-public-client".into())
    );
}
