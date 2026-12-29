---
"fideslayer-mcp-gateway": patch
---

Keep the property order of the owning-service specs when the build writes the tool catalog. The build script now enables `serde_json`'s `preserve_order` like the runtime does, so the build and the tests read the catalog in the same key order.
