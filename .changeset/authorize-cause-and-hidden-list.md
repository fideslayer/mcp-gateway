---
"fideslayer-mcp-gateway": patch
---
The Gateway logs why the authorization call to Auth Service failed. The catalog build accepts a `hidden` list per service in openapi/services.json and fails on an unknown name or an empty reason.
