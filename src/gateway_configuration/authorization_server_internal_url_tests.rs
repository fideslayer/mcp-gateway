use super::GatewayConfigurationError;
use super::authorization_server_internal_url::from_configured_value;

#[test]
fn blank_or_missing_means_not_configured() {
    assert_eq!(from_configured_value(None, false).unwrap(), None);
    assert_eq!(
        from_configured_value(Some("  ".into()), false).unwrap(),
        None
    );
}

#[test]
fn accepts_https_and_loopback_http_and_trims_the_trailing_slash() {
    assert_eq!(
        from_configured_value(
            Some("https://keycloak/auth/realms/fideslayer/".into()),
            false
        )
        .unwrap(),
        Some("https://keycloak/auth/realms/fideslayer".into())
    );
    assert!(from_configured_value(Some("http://localhost:8080/realm".into()), false).is_ok());
}

#[test]
fn plain_http_to_a_remote_host_needs_the_insecure_opt_in() {
    assert!(matches!(
        from_configured_value(Some("http://keycloak:8080/realm".into()), false),
        Err(GatewayConfigurationError::InternalUrlInsecureHttp(_))
    ));
    assert!(from_configured_value(Some("http://keycloak:8080/realm".into()), true).is_ok());
}

#[test]
fn rejects_a_value_that_is_not_a_url() {
    assert!(matches!(
        from_configured_value(Some("not a url".into()), true),
        Err(GatewayConfigurationError::InternalUrlNotAUrl(_))
    ));
}

#[test]
fn rejects_a_scheme_that_is_not_http() {
    assert!(matches!(
        from_configured_value(Some("ftp://keycloak/realm".into()), true),
        Err(GatewayConfigurationError::InternalUrlNotHttp(_))
    ));
}

#[test]
fn rejects_a_query_fragment_or_userinfo() {
    for value in [
        "https://keycloak/realm?x=1",
        "https://keycloak/realm#frag",
        "https://user@keycloak/realm",
    ] {
        assert!(
            matches!(
                from_configured_value(Some(value.into()), false),
                Err(GatewayConfigurationError::InternalUrlNotBare(_))
            ),
            "{value}"
        );
    }
}

struct Capture(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Capture {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn startup_error_logs_the_trace_code_it_returns() {
    let output = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || Capture(writer.clone()))
        .finish();
    let error = tracing::subscriber::with_default(subscriber, || {
        from_configured_value(Some("not a url".into()), false).unwrap_err()
    });
    let GatewayConfigurationError::InternalUrlNotAUrl(code) = error else {
        panic!("expected a not-a-URL error");
    };
    let logged = String::from_utf8(output.lock().unwrap().clone()).unwrap();
    assert!(logged.contains(&code), "{logged}");
}
