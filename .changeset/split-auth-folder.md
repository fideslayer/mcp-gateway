---
"fideslayer-mcp-gateway": patch
---

Split the crowded `auth` source folder into bearer, verification and test folders. The fake Auth Service test helper stays at the auth root for other modules. No behavior change.
