use http::{HeaderMap, HeaderValue, request::Parts};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;
use tracing::warn;

use super::request_trace_code::request_trace_code;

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

const DISCOVERY_TOKEN_HEADER: &str = "x-fideslayer-discovery-token";
const DISCOVERY_EXPIRES_HEADER: &str = "x-fideslayer-discovery-expires-at";

pub(crate) fn create_discovery_catalog_result(
    tool_name: &str,
    response_headers: &HeaderMap,
    body: Value,
    parts: Option<&Parts>,
) -> Value {
    if tool_name != "registry__list_flows" {
        return body;
    }
    let token = match response_headers
        .get(DISCOVERY_TOKEN_HEADER)
        .map(HeaderValue::to_str)
    {
        Some(Ok(token)) => token,
        dropped => {
            let trace_code = parts.and_then(request_trace_code);
            warn!(
                tool = %tool_name,
                reason = if dropped.is_none() { "missing" } else { "unreadable" },
                trace_code = trace_code.as_deref().map(tracing::field::display),
                "discovery token not returned to the caller"
            );
            return body;
        }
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
#[path = "create_discovery_catalog_result_tests.rs"]
mod tests;
