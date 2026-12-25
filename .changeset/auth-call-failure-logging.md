---
"fideslayer-mcp-gateway": patch
---

Share one logger for failed Auth Service calls between token verification and authorization, and make the verify log tests abort their fake Auth Service and use a real closed port.
