use std::sync::Arc;

use axum::{Json, extract::State, http::HeaderMap, response::IntoResponse};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::warn;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub client: Client,
}

#[derive(Debug, Deserialize)]
pub struct McpRequest {
    pub jsonrpc: Option<String>,
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Debug, Serialize)]
struct McpResponse {
    jsonrpc: &'static str,
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<McpError>,
}

#[derive(Debug, Serialize)]
struct McpError {
    code: i32,
    message: &'static str,
}

const TOOLS: &[(&str, &str)] = &[
    ("list_flows", "List configured QA flows."),
    ("get_flow", "Read one configured QA flow by flow_id."),
    ("get_run_status", "Read one run status by run_id."),
    ("get_run_report", "Read one run Report by run_id."),
    (
        "list_run_evidence",
        "List one run Evidence Bundle artifacts by run_id.",
    ),
];

pub async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": "fideslayer-mcp-gateway" }))
}

pub async fn mcp(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<McpRequest>,
) -> impl IntoResponse {
    let id = request.id.clone();
    let response = match handle(&state, &headers, request).await {
        Ok(result) => McpResponse {
            jsonrpc: "2.0",
            id,
            result: Some(result),
            error: None,
        },
        Err(error) => McpResponse {
            jsonrpc: "2.0",
            id,
            result: None,
            error: Some(error),
        },
    };
    Json(response)
}

async fn handle(
    state: &AppState,
    headers: &HeaderMap,
    request: McpRequest,
) -> Result<Value, McpError> {
    if request.jsonrpc.as_deref() != Some("2.0") {
        return Err(error(-32600));
    }
    match request.method.as_str() {
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "serverInfo": { "name": "fideslayer-mcp-gateway", "title": "FidesLayer MCP Gateway", "version": env!("CARGO_PKG_VERSION") },
            "instructions": "Customer-facing FidesLayer gateway. Authorization and tenant/workspace/System policy are enforced before product operations.",
            "capabilities": { "tools": {} }
        })),
        "notifications/initialized" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => call_product_mcp(state, headers, request.params).await,
        _ => Err(error(-32601)),
    }
}

fn tools() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|(name, description)| {
            json!({
                "name": name, "description": description,
                "inputSchema": schema(name)
            })
        })
        .collect()
}

fn schema(name: &str) -> Value {
    let required = match name {
        "get_flow" => vec!["flow_id"],
        _ if name.contains("run") || name == "list_run_evidence" => vec!["run_id"],
        _ => vec![],
    };
    let properties = if required.is_empty() {
        json!({})
    } else {
        json!({ required[0]: { "type": "string" } })
    };
    json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
}

async fn call_product_mcp(
    state: &AppState,
    headers: &HeaderMap,
    params: Value,
) -> Result<Value, McpError> {
    let auth = headers.get("authorization").and_then(|v| v.to_str().ok());
    if state.config.require_auth && !auth.is_some_and(|v| v.starts_with("Bearer ")) {
        return Err(error(-32001));
    }
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| error(-32602))?;
    if !TOOLS.iter().any(|(tool, _)| *tool == name) && !state.config.allow_mutations {
        return Err(error(-32601));
    }
    let mut request = state
        .client
        .post(format!("{}/mcp", state.config.product_api_url))
        .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params }));
    if let Some(value) = auth {
        request = request.header("authorization", value);
    }
    let response = request.send().await.map_err(|_| error(-32003))?;
    if !response.status().is_success() {
        warn!(status = %response.status(), "product MCP request failed");
        return Err(error(-32003));
    }
    response.json::<Value>().await.map_err(|_| error(-32003))
}

fn error(code: i32) -> McpError {
    let message = match code {
        -32600 => "Invalid MCP request",
        -32601 => "Method or tool not found",
        -32602 => "Invalid parameters",
        -32001 => "Authentication required",
        -32003 => "Upstream product service unavailable",
        _ => "MCP request failed",
    };
    McpError { code, message }
}

#[cfg(test)]
mod tests {
    use super::tools;

    #[test]
    fn exposes_only_read_only_gateway_tools_by_default() {
        let names: Vec<_> = tools()
            .into_iter()
            .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
            .collect();
        assert_eq!(
            names,
            [
                "list_flows",
                "get_flow",
                "get_run_status",
                "get_run_report",
                "list_run_evidence"
            ]
        );
    }
}
