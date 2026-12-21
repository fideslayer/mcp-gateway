---
"fideslayer-mcp-gateway": patch
---

OAuth discovery rejects plain-http authorization, token and revocation endpoints on remote hosts, and any non-http(s) scheme, unless MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER is set.
