---
"fideslayer-mcp-gateway": patch
---

Every outgoing call of the gateway now sends the trace headers, so a trace is not cut at the Auth Service, the authorization server or analytics.
