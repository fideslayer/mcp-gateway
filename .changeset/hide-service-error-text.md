---
"fideslayer-mcp-gateway": patch
---

When an owning service fails, or rejects a call for a reason that is our fault, the caller no longer gets the service's error text. The caller gets the failed status and the cause, for example "Service request failed (HTTP 500): the FidesLayer service failed; the fault is on our side". A 504 on a write tool gets the timed-out reply, because the change may already be done. The text of a caller mistake does not change. The server log keeps the status, the trace id and a short form of the service's error text.
