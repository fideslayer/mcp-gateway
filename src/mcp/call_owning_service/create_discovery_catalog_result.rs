use http::HeaderMap;
use serde_json::{Value, json};

const DISCOVERY_TOKEN_HEADER: &str = "x-fideslayer-discovery-token";
const DISCOVERY_EXPIRES_HEADER: &str = "x-fideslayer-discovery-expires-at";

pub(crate) fn create_discovery_catalog_result(
    tool_name: &str,
    response_headers: &HeaderMap,
    body: Value,
) -> Value {
    if tool_name != "registry__list_flows" {
        return body;
    }
    let Some(token) = response_headers
        .get(DISCOVERY_TOKEN_HEADER)
        .and_then(|value| value.to_str().ok())
    else {
        return body;
    };
    let expires_at = response_headers
        .get(DISCOVERY_EXPIRES_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<i64>().ok());
    json!({
        "flows": body,
        "capability_token": token,
        "expires_at": expires_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_only_mcp_flow_lists_with_discovery_metadata() {
        let mut headers = HeaderMap::new();
        headers.insert(DISCOVERY_TOKEN_HEADER, "token".parse().expect("header"));
        headers.insert(DISCOVERY_EXPIRES_HEADER, "123".parse().expect("header"));
        let wrapped = create_discovery_catalog_result(
            "registry__list_flows",
            &headers,
            json!([{ "name": "checkout" }]),
        );
        assert_eq!(wrapped["capability_token"], "token");
        assert_eq!(wrapped["expires_at"], 123);

        let unchanged = create_discovery_catalog_result(
            "registry__get_flow",
            &headers,
            json!({ "id": "flow-1" }),
        );
        assert_eq!(unchanged["id"], "flow-1");
    }
}
