---
"fideslayer-mcp-gateway": minor
---

Expose the `upload_run_artifact` tool. The Gateway now accepts MCP request bodies up to 8 MiB, the Registry limit for this upload, so a 5 MiB file sent as base64 fits. A request over the limit gets a JSON-RPC error that names the cause, the limit, the next step and a trace code, instead of an empty HTTP 413.
