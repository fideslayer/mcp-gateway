---
"fideslayer-mcp-gateway": minor
---

Support several repositories per System: move the Registry contract to cb3c024. New tools list, set and delete the linked GitHub repositories of a System. The pull request gate tools accept `repository_id`. The Registry operation `upload_run_artifact` is hidden from the tool catalog: the Gateway request limit (4 MiB) is below the Registry file limit (5 MiB), so a large upload fails with an empty HTTP 413 (refs #286). The Gateway now logs why an Auth Service call failed.
