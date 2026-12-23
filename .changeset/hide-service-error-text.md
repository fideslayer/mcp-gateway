---
"fideslayer-mcp-gateway": patch
---

When an owning service fails, or rejects a call for a reason that is our fault, the caller no longer gets the service's error text. The caller gets the same "Service unavailable" reply as for a service that cannot be reached. The text of a caller mistake does not change. The server log keeps the status, the trace id and a short form of the service's error text.
