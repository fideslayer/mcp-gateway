use super::verified_bearer_headers::verified_bearer_headers;
use http::{Request, header::AUTHORIZATION};

#[test]
fn fails_closed_without_a_bearer() {
    assert!(verified_bearer_headers(&Request::new(()).into_parts().0).is_err());
}

#[test]
fn marks_bearer_sensitive_and_excludes_other_headers() {
    let request = Request::builder()
        .header(AUTHORIZATION, "Bearer test-secret")
        .header("cookie", "secret-cookie")
        .header("x-auth-service-key", "spoofed")
        .body(())
        .unwrap();
    let headers = verified_bearer_headers(&request.into_parts().0).unwrap();
    assert_eq!(headers.len(), 1);
    assert!(headers[AUTHORIZATION].is_sensitive());
    assert!(!format!("{headers:?}").contains("test-secret"));
}
