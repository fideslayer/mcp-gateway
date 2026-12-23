---
"fideslayer-mcp-gateway": patch
---

Every outgoing call from the gateway now sends the `traceparent` header, so a trace is not cut there. The gateway never forwards `tracestate` or baggage.
