---
"fideslayer-mcp-gateway": patch
---

`/oauth/authorize` accepts an HTTPS client ID URL (a Client ID Metadata Document) alongside the shared public client ID. The gateway fetches the document without redirects, within a time and size limit, and only from public addresses, then checks that its `client_id` matches the URL and that it lists the request's redirect URI. The metadata endpoint advertises `client_id_metadata_document_supported`.
