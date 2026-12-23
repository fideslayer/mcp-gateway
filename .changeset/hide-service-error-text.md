---
"fideslayer-mcp-gateway": patch
---

A 5xx reply of an owning service no longer shows the service's error text. The caller gets the status, a plain cause and a trace code to match with the server log. For a tool that writes, the text says that a change can be applied already. A service that cannot be reached also gives a trace code.
