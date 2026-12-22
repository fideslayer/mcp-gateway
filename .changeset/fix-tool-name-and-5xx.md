---
"fideslayer-mcp-gateway": patch
---

Unknown or hidden tools now get a short error that names the tool and says to use `tools/list`. Service 5xx errors no longer return the service's error text; the caller gets a trace code to match against the server log.
