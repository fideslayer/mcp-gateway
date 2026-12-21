---
"fideslayer-mcp-gateway": patch
---

OAuth discovery rejects plain-http authorization, token and revocation endpoints on remote hosts, and any non-http(s) scheme. Plain-http remote endpoints are accepted only when MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER is set and the issuer itself is http.
