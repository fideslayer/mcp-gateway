//! Tests the reader that build.rs runs, from the same source file.

#[path = "../../../build/contract_json_reply.rs"]
mod contract_json_reply;

use contract_json_reply::json_statuses;
use serde_json::{Map, Value, json};

fn operation(responses: &Value) -> Map<String, Value> {
    json!({ "responses": responses })
        .as_object()
        .unwrap()
        .clone()
}

#[test]
fn json_statuses_are_kept_per_status() {
    let op = operation(&json!({
        "200": { "content": { "application/json": {} } },
        "204": { "description": "no content" },
        "202": { "content": { "text/html": {} } },
        "500": { "content": { "application/json": {} } }
    }));
    assert_eq!(json_statuses(&op).unwrap(), vec![200]);
}

#[test]
fn json_media_types_match_with_parameters_case_and_suffix() {
    for media in [
        "application/json; charset=utf-8",
        "Application/JSON",
        "application/problem+json",
    ] {
        let op = operation(&json!({ "201": { "content": { (media): {} } } }));
        assert_eq!(json_statuses(&op).unwrap(), vec![201], "{media}");
    }
    let op = operation(&json!({ "200": { "content": { "text/plain": {} } } }));
    assert!(json_statuses(&op).unwrap().is_empty());
}

#[test]
fn a_2xx_range_declaring_json_fails_the_build() {
    let op = operation(&json!({ "2XX": { "content": { "application/json": {} } } }));
    assert!(json_statuses(&op).is_err());
}
