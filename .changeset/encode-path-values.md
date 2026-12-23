---
"fideslayer-mcp-gateway": patch
---

Encode path values of a tool call. Send raw values; the Gateway encodes them. A path value that cannot be used returns an error that names the parameter. A rejected owning service call now also logs the trace id of that service.
