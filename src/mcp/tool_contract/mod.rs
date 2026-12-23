//! Offline contract export. Tool definitions are composed by the production list builder.
mod audit;
mod legacy;
mod outputs;
mod provenance;
#[cfg(test)]
mod tests;

use std::{collections::BTreeMap, path::Path};

use serde_json::{Value, json};

use super::{
    available_mcp_tool_catalog::AvailableMcpToolCatalog,
    call_owning_service::create_discovery_catalog_result::create_discovery_catalog_result,
    create_mcp_tool_call_result::{
        create_failed_mcp_tool_call_result, create_successful_mcp_tool_call_result,
    },
    custom_tools::list_workspaces_service::WorkspaceList,
    server_handler::list_tools::build_result::build_result,
};
use crate::request_trace_code::append_trace_code_block;

/// `export-tool-contract` as the first argument prints the contract and exits instead of starting the server.
pub(crate) fn export_and_exit_if_requested() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() != Some("export-tool-contract") {
        return Ok(());
    }
    println!("{}", serde_json::to_string_pretty(&export()?)?);
    std::process::exit(0);
}

pub(crate) fn export() -> Result<Value, Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (urls, mut outputs, upstream_hash) = outputs::collect(root)?;
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&urls)?;
    let read_only = build_result(&catalog, false);
    let read_write = build_result(&catalog, true);
    let mut contracts = BTreeMap::new();
    let mut gaps = Vec::new();
    for tool in &read_write.tools {
        let name = tool.name.to_string();
        let output = outputs
            .remove(&name)
            .ok_or_else(|| format!("Missing output schema for {name}"))?;
        audit::audit_schema(&output, &output, "#", &mut Vec::new(), &mut gaps, &name);
        contracts.insert(name, json!({"input": tool.input_schema, "output": output}));
    }
    Ok(json!({
        "wire_examples": wire_examples()?,
        "format_version": 1, "generator_version": "gateway-tool-contract/1",
        "legacy_registry_tools": legacy::tools(),
        "source": provenance::source(root, upstream_hash)?,
        "profiles": {"read_only": read_only, "read_write": read_write},
        "contracts": contracts, "contract_gaps": gaps,
        "encoding": {"success": "JSON.stringify(payload) in content[0].text; no structuredContent", "service_error": "text content with isError=true, then a text block 'trace code X' when traced","protocol_error": "MCP ErrorData", "non_json_success": "null"}
    }))
}

/// Results serialized by the production result builders, for consumers to validate against.
fn wire_examples() -> Result<Value, Box<dyn std::error::Error>> {
    let workspace_payload = serde_json::to_value(WorkspaceList {
        workspace_ids: vec!["workspace-contract-example".into()],
    })?;
    let mut headers = http::HeaderMap::new();
    headers.insert("x-fideslayer-discovery-token", "example-token".parse()?);
    let flow_payload = create_discovery_catalog_result("registry__list_flows", &headers, json!([]));
    Ok(json!({
        "workspace": create_successful_mcp_tool_call_result(&workspace_payload),
        "flow_discovery": create_successful_mcp_tool_call_result(&flow_payload),
        "null_success": create_successful_mcp_tool_call_result(&Value::Null),
        "service_error": append_trace_code_block(
            create_failed_mcp_tool_call_result("Service request failed"),
            Some("4bf92f3577b34da6a3ce929d0e0e4736"),
        )
    }))
}

#[cfg(test)]
mod trace_code_tool_calls {
    use axum::{body::Body, extract::Request};
    use serde_json::json;

    use crate::request_trace_code::tests::{READ, check, mcp_app, post};

    fn call(params: &serde_json::Value, scopes: &[&str]) -> Request<Body> {
        let rpc = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params });
        post(&rpc.to_string(), scopes)
    }

    #[tokio::test]
    async fn tool_call_errors_carry_the_trace_code_and_log_it() {
        let unknown = call(&json!({ "name": "no__such_tool", "arguments": {} }), READ);
        check("unknown tool", mcp_app(), unknown, true).await;
        let args = json!({ "workspace_id": "workspace_1" });
        let get_run = json!({ "name": "registry__get_run", "arguments": args });
        check("missing scope", mcp_app(), call(&get_run, &[]), true).await;
    }
}
