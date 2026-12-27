---
"fideslayer-mcp-gateway": patch
---

POST, PUT and PATCH tools with no request body send `Content-Length: 0`, so the owning service no longer answers HTTP 411.
