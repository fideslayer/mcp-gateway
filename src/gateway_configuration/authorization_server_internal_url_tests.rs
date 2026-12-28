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
    assert!(from_configured_value(Some("http://keycloak:8080/realm".into()), false).is_err());
    assert!(from_configured_value(Some("http://keycloak:8080/realm".into()), true).is_ok());
}

#[test]
fn rejects_a_value_that_is_not_an_http_url() {
    assert!(from_configured_value(Some("keycloak:8080".into()), true).is_err());
    assert!(from_configured_value(Some("ftp://keycloak/realm".into()), true).is_err());
}

#[test]
fn rejects_a_query_fragment_or_userinfo() {
    assert!(from_configured_value(Some("https://keycloak/realm?x=1".into()), false).is_err());
    assert!(from_configured_value(Some("https://keycloak/realm#frag".into()), false).is_err());
    assert!(from_configured_value(Some("https://user@keycloak/realm".into()), false).is_err());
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
    let GatewayConfigurationError::Invalid(_, message) = error;
    let code = message
        .rsplit("trace code ")
        .next()
        .unwrap()
        .trim_end_matches(')');
    let logged = String::from_utf8(output.lock().unwrap().clone()).unwrap();
    assert!(logged.contains(code), "{logged}");
}
