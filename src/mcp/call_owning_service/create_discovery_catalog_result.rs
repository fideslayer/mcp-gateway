use http::HeaderMap;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize, JsonSchema)]
pub(crate) struct DiscoveryCatalog<T> {
    pub flows: T,
    pub capability_token: String,
    pub expires_at: NullableTimestamp,
}

// Option<T> is optional in deserialization-mode schemas; the wire field is always present,
// including null. An explicit untagged union preserves both presence and nullability.
#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
pub(crate) enum NullableTimestamp {
    Value(i64),
    Null,
}

/// Schema of the same envelope serialized below, with the owning-service payload schema.
pub(crate) fn output_schema(flows: Value) -> Value {
    let mut settings = schemars::generate::SchemaSettings::draft2020_12();
    settings.inline_subschemas = true;
    let mut schema = serde_json::to_value(
        settings
            .into_generator()
            .into_root_schema_for::<DiscoveryCatalog<Value>>(),
    )
    .expect("schema");
    schema["properties"]["flows"] = flows;
    schema
}

pub(super) const DISCOVERY_TOKEN_HEADER: &str = "x-fideslayer-discovery-token";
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
    serde_json::to_value(DiscoveryCatalog {
        flows: body,
        capability_token: token.to_owned(),
        expires_at: expires_at.map_or(NullableTimestamp::Null, NullableTimestamp::Value),
    })
    .expect("discovery serialization")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
