---
"fideslayer-mcp-gateway": patch
---

When an approval link is expired, reused or invalid, `/oauth/approve` now redirects to the approval page with `error=request_expired`. Without a configured approval page it still shows its own "This request expired" page.
