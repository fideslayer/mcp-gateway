use super::inline;
use serde_json::{json, Map};

#[test]
fn keeps_sibling_key_order_after_a_ref() {
    let mut schemas = Map::new();
    schemas.insert("Thing".to_owned(), json!({ "type": "object" }));
    let mut value =
        json!({ "$ref": "#/components/schemas/Thing", "zeta": 1, "alpha": 2, "mid": 3 });

    inline(&mut value, &schemas).unwrap();

    let keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["type", "zeta", "alpha", "mid"]);
}
