use std::collections::BTreeMap;

#[test]
fn loads_the_catalog_embedded_by_the_build() {
    let catalog = super::ToolCatalog::from_generated(&BTreeMap::from([
        ("billing".into(), "http://billing.internal".into()),
        ("product".into(), "http://product.internal".into()),
    ]))
    .unwrap();
    let tool = catalog.get("product__get_item", false).unwrap();
    assert_eq!(tool.base_url, "http://product.internal");
    assert_eq!(tool.path, "/items/{id}");
    assert_eq!(
        tool.tool().input_schema["properties"]["path"]["properties"]["id"]["type"],
        "string"
    );
}

#[test]
fn generated_services_are_namespaced_and_mutations_stay_hidden() {
    let catalog = super::ToolCatalog::from_generated(&BTreeMap::from([
        ("billing".into(), "http://billing.internal".into()),
        ("product".into(), "http://product.internal".into()),
    ]))
    .unwrap();
    assert!(catalog.get("product__list", false).is_some());
    assert!(catalog.get("billing__list", false).is_some());
    assert!(catalog.get("billing__create_invoice", false).is_none());
    assert!(catalog.get("billing__create_invoice", true).is_some());
    assert!(catalog.get("product__unexposed_create", true).is_none());
}
