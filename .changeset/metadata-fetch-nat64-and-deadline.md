---
"fideslayer-mcp-gateway": patch
---

The client ID metadata fetch refuses NAT64 addresses (`64:ff9b::/96`) that embed a non-public IPv4 address, and refuses the whole `64:ff9b:1::/48` local-use prefix. The 5 s limit now also covers the DNS lookup, so a slow resolver can no longer hold the authorize request open.
