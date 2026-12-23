---
"fideslayer-mcp-gateway": minor
---

Support several repositories per System: move the Registry contract to cb3c024. New tools list, set and delete the linked GitHub repositories of a System. The pull request gate tools accept `repository_id`, and a linked repository shows its own gate values. The Gateway hides `registry__upload_run_artifact`: the Gateway request limit (4 MiB) is below the Registry file limit (5 MiB).
