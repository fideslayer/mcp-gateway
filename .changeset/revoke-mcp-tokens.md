---
"fideslayer-mcp-gateway": minor
---

Add RFC 7009 token revocation at POST /oauth/revoke and advertise it in the authorization-server metadata. Auth0 revokes refresh tokens only; access tokens expire at their TTL.
