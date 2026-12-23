---
"fideslayer-mcp-gateway": minor
---

Support several repositories per System: move the Registry contract to cb3c024. New tools list, set and delete the linked GitHub repositories of a System. The pull request gate tools accept `repository_id`. Agents can upload Run files with `registry__upload_run_artifact`. The Gateway request limit stays 4 MiB, so a file over about 3 MiB is refused as before (the Registry permits 5 MiB). The Gateway now logs why an Auth Service call failed.
