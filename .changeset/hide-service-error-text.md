---
"fideslayer-mcp-gateway": patch
---

A 5xx reply of an owning service no longer shows the service's error text. The caller gets the status, a plain cause and a trace code; the server log keeps a short form of the service's error text. A service that cannot be reached and a call that cannot be signed also give a trace code. For a tool that writes, the text says when a change can be applied already.
