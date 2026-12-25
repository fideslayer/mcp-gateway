---
"fideslayer-mcp-gateway": patch
---
A failed call to an owning service (unreachable, a signing failure, or a reply status that the caller's request cannot cause) now logs at ERROR. The catalog build accepts a `hidden` list per service in openapi/services.json and fails on an unknown name, a name that the spec declares twice, an empty reason or an unknown key.
