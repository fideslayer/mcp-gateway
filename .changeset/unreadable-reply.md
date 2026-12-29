---
"fideslayer-mcp-gateway": patch
---

A successful owning-service reply that is empty or not JSON is an error, not an empty success, where the service's contract declares JSON for that status. A reply that is cut off is an error on every 2xx status. Raw artifact replies do not change.
