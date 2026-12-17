---
"fideslayer-mcp-gateway": patch
---

Require a bearer token on every `/mcp` path. Before, `/mcp/`, `/mcp/.well-known/*` and trailing-slash variants of the metadata path reached the MCP service without a token. Only the exact metadata path `GET /mcp/.well-known/oauth-protected-resource` stays public. Also serve protected-resource metadata at `/.well-known/oauth-protected-resource/mcp` (RFC 9728).
