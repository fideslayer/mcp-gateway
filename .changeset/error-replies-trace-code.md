---
"fideslayer-mcp-gateway": patch
---
Replies carry the trace id in an `x-trace-id` header when a trace is active. Error texts that the Gateway writes on `/mcp` end in "; trace code X" when a trace is active, including the 401 plain-text body and JSON-RPC messages.
