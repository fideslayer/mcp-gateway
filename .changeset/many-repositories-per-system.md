---
"fideslayer-mcp-gateway": minor
---

Support several repositories per System: move the Registry contract to cb3c024. New tools list, set and delete the linked GitHub repositories of a System. The pull request gate tools accept `repository_id`. Agents can upload Run files with `registry__upload_run_artifact` up to the Gateway request limit of 4 MiB: about 3 MiB of file, because base64 is about one third larger. The Registry permits 5 MiB. An oversized request now gets a JSON-RPC error that states the limit, and an unreadable request body gets its own error. Requests that the JSON-RPC guard refuses, and `Service unavailable` errors, carry a trace code when a trace is active.
