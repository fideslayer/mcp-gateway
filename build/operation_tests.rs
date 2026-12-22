use serde_json::json;

use super::{Service, parse};

#[test]
fn excludes_operations_marked_not_for_mcp() {
    let document = json!({
        "paths": {
            "/hidden": {
                "post": {
                    "operationId": "hidden",
                    "x-mcp-hide": true
                }
            },
            "/shown": {
                "post": {
                    "operationId": "shown",
                    "x-mcp-read-only": true
                }
            },
            "/not-here": {
                "post": { "operationId": "not_here" }
            }
        }
    });
    let tools = parse(
        &document,
        &Service {
            id: "registry".to_string(),
            spec_path: "registry/openapi.json".to_string(),
            hidden: [("not_here".to_string(), "reason".to_string())].into(),
        },
    )
    .expect("catalog parses");

    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, "registry__shown");
    assert!(tools[0].read_only);
}
