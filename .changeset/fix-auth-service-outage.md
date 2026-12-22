---
"fideslayer-mcp-gateway": patch
---

An Auth Service outage is no longer reported as a rejected token or a denied mutation. Sign-in answers 503 with `Retry-After` and no `WWW-Authenticate`, and a tool call says the authorization service is unavailable. Outbound Auth Service calls now time out after 10 seconds, and each outage is logged once with its cause and trace id.
