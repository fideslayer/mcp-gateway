---
"fideslayer-mcp-gateway": patch
---

When an owning service fails, or rejects a call for a reason that is our fault, the caller no longer gets the service's error text. The caller gets the status and a short plain cause. The text of a caller mistake does not change. The server log keeps a short form of the service's error text.
