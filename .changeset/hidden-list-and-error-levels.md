---
"fideslayer-mcp-gateway": patch
---
Faults of the Gateway and of the services it calls now log at ERROR. The catalog build accepts a `hidden` list per service in openapi/services.json and fails on an unknown name, a name that the spec declares twice, an empty reason or an unknown key.
