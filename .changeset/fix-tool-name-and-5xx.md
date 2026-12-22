---
"fideslayer-mcp-gateway": patch
---

Unknown or hidden tools now get a short error that names the tool and says to use `tools/list`. Service 5xx errors no longer return the service's error text; the caller gets a trace code to match against the server log. A 5xx on a tool that writes says a change may already be applied, so the caller checks before retrying. A tool name with extra spaces is no longer quoted as a missing tool.
