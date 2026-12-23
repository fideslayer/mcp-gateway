# FidesLayer MCP Gateway

Customer-facing global MCP gateway for FidesLayer. It is the external boundary for customer personal agents. It is not a second Registry MCP: internal and external agents use the same approved FidesLayer Registry MCP contract, while this service provides the external authentication, authorization, compatibility, and capability boundary.

## Public service boundary

This repository implements the global/customer MCP only:

```text
https://mcp.fideslayer.com/mcp
```

The docs-only MCP is a separate service at `https://docs.fideslayer.com/mcp`. It is not implemented here, is not an alias for this gateway, and must not share this gateway's tool list or credentials.

## Current baseline

- `POST /mcp` — stateless MCP 2026-07-28 Streamable HTTP transport with MCP tool routing
- `GET /health` — liveness endpoint
- The OpenAPI-derived catalog is generated during the build from pinned canonical-contract submodules and embedded in the binary; startup never fetches or parses OpenAPI
- Every supported OpenAPI operation becomes a namespaced MCP tool at build time; mutations remain hidden by default
- The gateway uses the current stateless MCP Streamable HTTP transport: it does not mint, require, or persist `mcp-session-id` values
- `Authorization: Bearer <access-token>` is required by default for tool calls; Auth Service validates the user token and projects trusted subject, workspace, scope, and capability context
- Mutation tools are visible only to principals with both `fideslayer:write` and Auth Service's effective `write` capability
- Registry authorization remains authoritative: tenant/workspace/System authorization and capability policy must be enforced by the Registry before state-changing operations; the gateway never forwards the caller bearer to owning services; Registry verifies the internal key and signed identity, then requests an authoritative Auth Service membership/action decision.
- The gateway must preserve the shared Registry MCP tool names, schemas, semantics, and error contract; it must not invent a parallel customer-only domain model

The internal FidesLayer agent and a customer's personal agent are different client roles, not different Registry contracts. The system has three distinct agent layers:

1. **User Custom Agent** — the customer's own Claude/Cursor/IDE/personal agent. It connects to FidesLayer through the global MCP Gateway and receives only customer-authorized company MCP capabilities.
2. **User-Facing Agent** — the FidesLayer UI agent behind the chat/assistant experience. It is operated by FidesLayer for the signed-in user, uses the same company MCP contract, and must execute with the user's authenticated tenant/workspace/System context. It is not the customer's custom agent and is not a runtime worker.
3. **Runtime Agents** — short-lived agents launched to execute a Flow inside a configured test environment. They use private execution MCPs such as browser/email tooling and produce Runs, Reports, and Evidence. They are not exposed as customer MCP clients and should not receive the global gateway's customer surface by default.

The User Custom Agent and User-Facing Agent converge on the same Registry-owned company MCP operations. Runtime Agents consume the resulting run/session context and use execution capabilities to perform the work. Credentials, lifecycle, tenant scope, mutation policy, observability, and exposed capabilities remain role-specific.

This initial service delegates bearer-token validation to the trusted Auth Service; it fails closed when authentication or an authorized workspace selection is missing and returns safe, non-sensitive MCP errors.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `MCP_GATEWAY_BIND` | `127.0.0.1:8080` | Listen address |
| `REGISTRY_URL` | `http://127.0.0.1:8787` | Registry base URL |
| `MCP_OPENAPI_BASE_URLS` | `{"registry":REGISTRY_URL}` | JSON object mapping embedded service IDs to their runtime base URLs |
| `MCP_REQUIRE_AUTH` | `true` | Mandatory: Auth0-issued Bearer tokens are validated by Auth Service; `false` is rejected at startup |
| `MCP_DOWNSTREAM_API_KEY` | — | Internal Registry key |
| `MCP_DOWNSTREAM_CONTEXT_SECRET` | — | HMAC key for signed downstream context assertions |
| `AUTH_SERVICE_URL` | — | Trusted internal Auth Service base URL |
| `AUTH_SERVICE_API_KEY` | — | Internal key for Auth Service verification calls |
| `MCP_AUTHORIZATION_SERVER` | — | HTTPS OAuth authorization-server URL advertised in protected-resource metadata |
| `MCP_RESOURCE_URI` | `https://mcp.fideslayer.com` | Canonical public MCP resource URI; local Compose may explicitly use a loopback URI |
| `MCP_RESOURCE_METADATA_URL` | `{MCP_RESOURCE_URI}/.well-known/oauth-protected-resource` | Protected Resource Metadata URL advertised on `401`; override only if it is not derivable from `MCP_RESOURCE_URI` |
| `MCP_ALLOWED_ORIGINS` | resource origin | Comma-separated browser origins allowed at the MCP transport boundary |
| `MCP_ALLOW_LOOPBACK_HTTP_RESOURCE` | `false` | Permit an authenticated `http://127.0.0.1` or `http://localhost` resource only for local development |
| `MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER` | `false` | Permit a non-loopback `http://` `MCP_AUTHORIZATION_SERVER` for on-prem deployments on a trusted network; the default requires HTTPS |
| `MCP_AUTHORIZATION_SERVER_INTERNAL_URL` | — | Optional `http(s)://` base URL the gateway uses to fetch OAuth discovery server-side, for example a service address inside a private network. Unset uses `MCP_AUTHORIZATION_SERVER`. The advertised issuer is unchanged; token and revocation endpoints still come from the discovery document |
| `MCP_REQUIRED_SCOPE` | `fideslayer:read` | Scope required for every tool call |
| `MCP_WRITE_SCOPE` | `fideslayer:write` | Additional scope required for mutations |
| `POSTHOG_PROJECT_TOKEN` | — | Public PostHog project token; unset or blank disables server-side `mcp tool called` events |
| `POSTHOG_HOST` | `https://eu.i.posthog.com` | PostHog capture host used when `POSTHOG_PROJECT_TOKEN` is set |
| `MCP_OAUTH_CLIENT_ID` | — | Shared public Auth0 client ID returned to every MCP client by `/register`; blank or unset answers 503 on `/register`, `/oauth/authorize` and `/oauth/token` |
| `MCP_APPROVAL_PAGE_URL` | — | Web page where the signed-in person approves agent access; `/oauth/authorize` sends the browser there first. HTTPS, or `http` on loopback only. Blank or unset answers 503 on `/oauth/authorize` |
| `MCP_OAUTH_AUTHORIZE_URL` | — | Overrides the authorization endpoint found in the issuer OpenID configuration. HTTPS, or `http` on loopback only |
| `MCP_OAUTH_TOKEN_URL` | — | Overrides the token endpoint found in the issuer OpenID configuration. HTTPS, or `http` on loopback only |
| `MCP_OAUTH_REVOCATION_URL` | — | Overrides the revocation endpoint (RFC 7009, `POST /oauth/revoke`) found in the issuer OpenID configuration, else `{issuer}/oauth/revoke`. HTTPS, or `http` on loopback only |
| `MCP_OAUTH_SEND_AUDIENCE` | `true` | Send the `audience` parameter on `/oauth/authorize`; set `false` for issuers that reject it |

The gateway answers OAuth dynamic client registration itself and never calls Auth0 for it. It serves `/.well-known/oauth-authorization-server`, `/register`, `/oauth/authorize`, `/oauth/callback`, `/oauth/token` and `/oauth/revoke`. Auth0 does not accept any-port loopback callbacks, so the gateway proxies the authorization-code flow: register `<MCP_RESOURCE_URI>/oauth/callback` as the allowed callback URL of the shared Auth0 client, and the gateway forwards each code to the client's own loopback redirect URI or to one of the two exact Claude connector callbacks (`https://claude.ai/api/mcp/auth_callback`, `https://claude.com/api/mcp/auth_callback`).

## Run and verify

Initialize the pinned OpenAPI contract before building; the catalog generator
reads it at build time:

```sh
git submodule update --init --recursive
```

```sh
cargo run
curl http://127.0.0.1:8080/health
```

To build and push the staging image to a local `registry:2`, without GCP, run `sh scripts/staging-image-local.sh`.

The `/mcp` endpoint uses the MCP 2026-07-28 stateless Streamable HTTP transport. Each JSON-RPC request is an independent `POST /mcp` with the user's Bearer token. Responses are JSON or an SSE stream scoped to that request; the gateway does not issue or accept protocol-level sessions.
It accepts only protocol version `2026-07-28`, requires matching per-request MCP metadata and HTTP headers, and rejects browser `Origin` values outside `MCP_ALLOWED_ORIGINS`.

### Use the MCP Inspector

With the local gateway running, the gateway answers dynamic client registration itself. `POST /register` returns the shared public client ID, so no Auth0 client registration is needed. Get that client ID from the gateway (replace `<gateway>` with the gateway base URL, for example `http://127.0.0.1:8080`):

```sh
curl -s -X POST <gateway>/register -H 'content-type: application/json' -d '{"redirect_uris":["http://127.0.0.1:33418/callback"]}'
```

Then launch the MCP Inspector TUI with the gateway endpoint, the `client_id` from that response, and the Inspector's own callback URL:

```sh
pnpm dlx @modelcontextprotocol/inspector --tui \
  --transport http \
  --server-url http://127.0.0.1:8080/mcp \
  --client-id <client_id> \
  --callback-url http://localhost:6274/oauth/callback
```

Auth0 calls back to `<MCP_RESOURCE_URI>/oauth/callback`. The gateway forwards the authorization code to the Inspector's loopback redirect, so the Inspector receives it at `/oauth/callback`. Complete the browser OAuth flow when the Inspector opens it. The TUI then uses the acquired bearer token to discover and call the MCP tools available to the authenticated user.

### Use Claude Code

Claude Code needs only the gateway URL. The gateway answers dynamic client
registration itself through `POST /register`, which returns the shared public
client ID. Auth0 calls back to `<MCP_RESOURCE_URI>/oauth/callback`, and the
gateway forwards the authorization code to the client's loopback redirect or Claude connector callback:

```sh
claude mcp add --transport http fideslayer http://127.0.0.1:8080/mcp
```

Run `/mcp` inside Claude Code, authenticate `fideslayer` in the browser, and
accept the consent prompt for the `fideslayer:read` and `fideslayer:write`
scopes.

### Multi-spec OpenAPI catalog

The catalog is generated by `build.rs` from the checked-in service manifest at
`openapi/services.json` and the pinned canonical contract submodules it
references. The initial source is the `fideslayer/registry` submodule at
`openapi/contracts/registry/openapi.json`. Every supported operation that is not
hidden and has a non-empty `operationId` becomes a tool during the build. The
deterministic generated catalog is compiled into the binary. Builds fail if a
contract is malformed, a supported operation lacks an `operationId`, or two
operations produce the same namespaced tool name. Runtime does not accept
specification paths or URLs and never fetches or parses an OpenAPI document.

Runtime deployment configuration may only map embedded service IDs to trusted
base URLs. `REGISTRY_URL` supplies `registry`; use `MCP_OPENAPI_BASE_URLS` for
additional services:

```json
{
  "registry": "http://registry:8787",
  "billing": "http://billing:8080"
}
```

To add a service, add its canonical contract repository as another submodule
under `openapi/contracts/`, then add one `{ "id", "spec_path" }` entry for its
real OpenAPI path to `openapi/services.json`. The manifest accepts any number
of such service entries; paths are relative to the manifest, so each can point
inside a different submodule. Do not copy contract files into this repository.
An entry can also carry `hidden`, a map of operationId to reason, and those
operations get no tool. The build fails on a name that matches no operation, on
a name that the spec declares more than once, on an empty reason and on an
unknown key.
Every supported operation that is not hidden is exposed under the stable
namespaced tool name `<service-id>__<operation-id>`, preventing collisions between
independent APIs.
The generated input uses separate `path`, `query`, and `body` objects, which
are sent to the configured REST operation. Non-read-only operations are visible
and callable only when the authenticated principal has both `MCP_WRITE_SCOPE`
and the effective `write` capability projected by Auth Service. There is no
global mutation allowlist environment variable. The gateway never treats
requested capability or `can_request_write` as write authorization. Auth Service
responses that predate capability fields
remain read-only, so mutations fail closed during a rolling deployment.

The gateway uses [`rmcp`](https://crates.io/crates/rmcp)'s Streamable HTTP
transport and dynamic `ServerHandler`; it does not hand-roll JSON-RPC or MCP
session management. `rmcp-openapi` 0.31.3 is intentionally not used because it
depends on `rmcp` 1.x while this gateway uses `rmcp` 3.1.1.

## Development hooks

Install the tracked git hooks (pre-commit, post-merge and others) once per checkout:

```sh
./scripts/install-hooks.sh
```

There is no pre-push hook. CI runs the checks listed in
`.github/workflows/checks.yml` on each pull request. Two checks stay manual,
because they need Docker, Chromium or live registry access:
`scripts/validate-registry-submodule.sh` and `scripts/check-signed-rest.sh`
(see that file's header).

The contract submodules are public: CI checks them out with the default repository
token and needs no extra secret.


## Security boundary

The gateway is fail-closed by default and now requires:

- Auth Service validation of external Bearer tokens for the configured audience; the gateway does not fetch JWKS or verify Auth0 tokens.
- Exact authenticated subject, authorized workspace selection, and `fideslayer:read` scope projection from Auth Service.
- `MCP_WRITE_SCOPE` plus Auth Service's effective `write` capability for every
  mutation.
- HTTP `401` with Protected Resource Metadata discovery for invalid credentials.
- Internal `MCP_DOWNSTREAM_API_KEY` and required `MCP_DOWNSTREAM_CONTEXT_SECRET` for the Registry.
- A versioned HMAC-SHA256 context assertion containing subject, workspace, epoch issuance time, and a per-request nonce.
- No caller bearer, unsigned principal, or arbitrary client headers forwarded downstream. The internal key and signed context go only to configured owning services; HTTP redirects are never followed.
- Read-only OpenAPI operations only; mutations remain disabled by default.

The Registry must verify the internal MCP key and HMAC assertion, enforce a short acceptance window for `issued_at`, authenticate the nonce, and enforce final workspace/System authorization. The v2
assertion has a short freshness window but no single-use nonce replay store. The gateway is not considered production-ready until that downstream enforcement and authenticated cross-tenant E2E are verified.

The assertion uses `v2\n{sub}\n{workspace_id}\n{issued_at}\n{nonce}\nmcp\nmcp_oauth\n-` as its canonical payload: the channel is always `mcp`, the credential type is always `mcp_oauth`, and the client is `-` because the gateway does not know the OAuth client id. It sends `x-fideslayer-context-version`, `-sub`, `-workspace-id`, `-issued-at`, `-nonce`, `-channel`, `-credential-type`, `-client`, and `-signature` headers. Profile and client names are not signed, so the gateway does not send them. Signatures are lowercase hexadecimal HMAC-SHA256 values.

Required production configuration is documented in `.env.example`. Never commit the downstream key or JWT credentials.

## Shared Registry MCP contract

Both client classes use the same company-owned Registry MCP contract:

```mermaid
flowchart LR
  classDef client fill:#075985,stroke:#7dd3fc,color:#fff
  classDef auth fill:#92400e,stroke:#fcd34d,color:#fff
  classDef gateway fill:#065f46,stroke:#6ee7b7,color:#fff
  classDef service fill:#7c2d12,stroke:#fdba74,color:#fff

  Auth0[Auth0<br/>login + OAuth token issuance]:::auth
  AuthService[Auth Service<br/>JWT validation + membership<br/>workspace + capability projection]:::auth
  Web[Web user-facing agent]:::client
  Custom[Customer agent<br/>Claude / Codex / Cursor]:::client
  Gateway[Global MCP Gateway<br/>tool routing + external policy]:::gateway
  Registry[Registry API<br/>final workspace / System ABAC]:::service

  Web -->|silent OAuth / PKCE<br/>MCP-audience user JWT| Auth0
  Custom -->|OAuth Authorization Code + PKCE<br/>MCP-audience user JWT| Auth0
  Web -->|user JWT<br/>MCP tools/list + tools/call| Gateway
  Custom -->|user JWT<br/>MCP tools/list + tools/call| Gateway
  Gateway -->|validate JWT + trusted context| AuthService
  Gateway -->|internal API key<br/>signed subject + workspace + nonce| Registry
```

The web user-facing agent and a customer's agent share this public MCP contract.
Auth Service owns identity and authorization; Registry enforces its decisions.
Gateway forwards signed service identity, never the caller bearer. Protocol
invariants live alongside `src/mcp/call_owning_service/`; regression prerequisites
are available with `sh scripts/check-signed-rest.sh --help`. Runtime agents and
their private tools remain separate from this customer MCP surface.

### Boundary rules

- **Shared:** Registry tool names, input schemas, result semantics, resource identifiers, and safe error meanings.
- **Internal-only:** private execution tools and service credentials; never customer-discoverable.
- **Customer-only boundary:** user authentication, tenant/workspace/System scope, rate limits, compatibility/version negotiation, and customer-safe observability.
- **Authoritative policy:** Registry remains the policy enforcement point for Registry resources; the gateway must not trust caller-supplied tenant or workspace identifiers.
- **Fail closed:** no token, invalid token, missing membership, disabled capability, or unsupported version must not reach a Registry mutation.

The gateway is a policy and compatibility boundary, not a second Registry data store. It must not expose internal tools, arbitrary REST/database access, raw credentials, or cross-tenant identifiers.

## Development quality gates

```sh
cargo fmt --all -- --check
cargo nextest run --locked
cargo clippy --locked --all-targets --all-features -- -D warnings
```

## License

Apache-2.0
