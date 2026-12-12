use std::collections::BTreeMap;

use super::read_service_base_urls_from_environment::parse_service_base_urls;

#[test]
fn parses_multiple_valid_service_base_urls() {
    let service_base_urls = parse_service_base_urls(
        r#"{"billing":"https://billing.example","registry":"http://registry:8787"}"#,
    )
    .unwrap();

    assert_eq!(
        service_base_urls,
        BTreeMap::from([
            ("billing".into(), "https://billing.example".into()),
            ("registry".into(), "http://registry:8787".into()),
        ])
    );
}

#[test]
fn rejects_invalid_json_service_base_urls() {
    assert!(parse_service_base_urls("not-json").is_err());
}

#[test]
fn rejects_empty_service_base_url_maps() {
    assert!(parse_service_base_urls("{}").is_err());
}

#[test]
fn rejects_invalid_service_ids_and_blank_urls() {
    for raw in [
        r#"{"":"https://registry.example"}"#,
        r#"{"registry-api":"https://registry.example"}"#,
        r#"{"registry":"  "}"#,
        r#"{"registry":" https://registry.example"}"#,
        r#"{"registry":"https://registry.example "}"#,
    ] {
        assert!(
            parse_service_base_urls(raw).is_err(),
            "expected {raw:?} to fail"
        );
    }
}

#[test]
fn rejects_service_base_urls_without_an_http_authority() {
    for raw in [
        r#"{"registry":"not-a-url"}"#,
        r#"{"registry":"https://"}"#,
        r#"{"registry":"ftp://registry.example"}"#,
    ] {
        assert!(
            parse_service_base_urls(raw).is_err(),
            "expected {raw:?} to fail"
        );
    }
}

#[test]
fn rejects_service_base_urls_with_queries() {
    let raw = r#"{"registry":"https://registry.example?source=environment"}"#;

    assert!(
        parse_service_base_urls(raw).is_err(),
        "expected {raw:?} to fail"
    );
}

#[test]
fn rejects_service_base_urls_with_fragments() {
    let raw = r#"{"registry":"https://registry.example#section"}"#;

    assert!(
        parse_service_base_urls(raw).is_err(),
        "expected {raw:?} to fail"
    );
}
