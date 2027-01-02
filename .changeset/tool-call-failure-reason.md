---
"fideslayer-mcp-gateway": patch
---

Log a fixed `reason` for each failed tool call, so a missing write capability, an Auth Service refusal, an unknown tool and a missing workspace selection can be told apart. The reason never holds error or downstream text, and replies and log levels do not change.
