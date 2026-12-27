---
"fideslayer-mcp-gateway": patch
---

Encode path values of a tool call. Send raw strings, numbers or booleans; the Gateway encodes them. Do not encode a value yourself, also not `artifact`: an encoded value is encoded again. A path value that cannot be used returns an error that names the parameter and says what to send. A refused path parameter is logged. The log line of a rejected owning service call now has the trace code of the request.
