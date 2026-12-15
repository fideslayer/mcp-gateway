use super::verified_bearer_headers::{discovery_bearer_headers, verified_bearer_headers};
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;
use http::{Request, header::AUTHORIZATION};

#[test]
fn scoped_tools_never_forward_the_caller_bearer() {
    let request = Request::builder()
        .header(AUTHORIZATION, "Bearer test-secret")
        .body(())
        .unwrap();
    let tool = read_only_available_mcp_tool("http://registry.test".into());
    let headers = discovery_bearer_headers(&tool, &request.into_parts().0).unwrap();
    assert!(headers.is_empty());
}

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
