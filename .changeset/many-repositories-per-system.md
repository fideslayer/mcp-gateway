---
"fideslayer-mcp-gateway": minor
---

Support several repositories per System: move the Registry contract to 3224e4cc, the version that is live. New tools list, set and delete the linked GitHub repositories of a System. The pull request gate tools accept `repository_id`. Two Registry operations are hidden from the tool catalog. `upload_run_artifact`: the Gateway request limit (4 MiB) is below the Registry file limit (5 MiB), so a large upload fails with an empty HTTP 413 (refs #286). `list_repository_systems`: it needs the caller's own sign-in, which the Gateway does not send to it. The Gateway now logs why an Auth Service call failed.
