---
"fideslayer-mcp-gateway": patch
---

Add optional `MCP_AUTHORIZATION_SERVER_INTERNAL_URL`. When set, OAuth discovery is fetched from that base URL instead of `MCP_AUTHORIZATION_SERVER`, while the advertised issuer stays the same.
