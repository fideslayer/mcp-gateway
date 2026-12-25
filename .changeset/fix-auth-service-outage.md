---
"fideslayer-mcp-gateway": patch
---

An Auth Service outage is no longer reported as a rejected token or a denied mutation. A refusal is only 401 or 403 from `/v1/verify`, and 401 or `allow: false` from `/v1/authorize`; any other status, a redirect or a 404 included, is an outage and allows nothing. Sign-in answers 503 with `Retry-After` (the Auth Service value when it is 1 to 60 seconds, else 5) and no `WWW-Authenticate`, and a tool call says the authorization service is unavailable. Outbound Auth Service calls now time out after 10 seconds, and each outage is logged once with its cause and trace id.
