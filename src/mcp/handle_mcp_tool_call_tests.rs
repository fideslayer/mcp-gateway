use rmcp::model::{CacheScope, ListToolsResult};

// Regression: MCP clients negotiating protocol >= 2026-07-28 (SEP-2549) reject a
// tools/list result whose `ttlMs`/`cacheScope` are absent. The handler must send
// them, and they must serialize under the camelCase wire names the client expects.
#[test]
fn list_tools_result_serializes_cache_directives() {
    let result = ListToolsResult {
        tools: Vec::new(),
        ttl_ms: Some(0),
        cache_scope: Some(CacheScope::Private),
        ..Default::default()
    };
    let json = serde_json::to_value(&result).expect("serialize");
    assert_eq!(json["ttlMs"], 0);
    assert_eq!(json["cacheScope"], "private");
}
