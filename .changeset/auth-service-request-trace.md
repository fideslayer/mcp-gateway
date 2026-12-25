---
"fideslayer-mcp-gateway": patch
---

Every outgoing HTTP call from the gateway to a service now sends the `traceparent` header, so a trace is not cut there. The telemetry exporter is not one of them. The gateway never forwards `tracestate` or baggage.
