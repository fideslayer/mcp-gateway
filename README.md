# FidesLayer MCP Gateway

Customer-facing global MCP gateway for FidesLayer. It is the external boundary for customer personal agents. It is not a second product MCP: internal and external agents use the same approved FidesLayer product MCP contract, while this service provides the external authentication, authorization, compatibility, and capability boundary.

## Public service boundary

This repository implements the global/customer MCP only:

```text
https://mcp.fideslayer.com/mcp
```

The docs-only MCP is a separate service at `https://docs.fideslayer.com/mcp`. It is not implemented here, is not an alias for this gateway, and must not share this gateway's tool list or credentials.

## Current baseline

- `POST /mcp` — `rmcp` Streamable HTTP transport with MCP tool routing
- `GET /health` — liveness endpoint
- A catalog is built at startup from one or more independently owned OpenAPI documents
- Only operations explicitly annotated with `x-mcp` are exposed; mutations remain hidden by default
- The MCP session is managed by `rmcp` with standard `mcp-session-id` responses
- `Authorization: Bearer <user-token>` is required by default for tool calls and is validated at the gateway; the original token is never forwarded downstream
- Mutations are disabled by default (`MCP_ALLOW_MUTATIONS=false`)
- Product authorization remains authoritative: customer authentication, tenant/workspace/System authorization, and capability policy must be enforced by the Product API before state-changing operations
- The gateway must preserve the shared product MCP tool names, schemas, semantics, and error contract; it must not invent a parallel customer-only domain model

The internal FidesLayer agent and a customer's personal agent are different client roles, not different product contracts. The system has three distinct agent layers:

1. **User Custom Agent** — the customer's own Claude/Cursor/IDE/personal agent. It connects to FidesLayer through the global MCP Gateway and receives only customer-authorized company MCP capabilities.
2. **User-Facing Agent** — the FidesLayer UI agent behind the product chat/assistant experience. It is operated by FidesLayer for the signed-in user, uses the same company MCP contract, and must execute with the user's authenticated tenant/workspace/System context. It is not the customer's custom agent and is not a runtime worker.
3. **Runtime Agents** — short-lived agents launched to execute a Flow inside a configured test environment. They use private execution MCPs such as browser/email tooling and produce Runs, Reports, and Evidence. They are not exposed as customer MCP clients and should not receive the global gateway's customer surface by default.

The User Custom Agent and User-Facing Agent converge on the same product-owned company MCP operations. Runtime Agents consume the resulting run/session context and use execution capabilities to perform the work. Credentials, lifecycle, tenant scope, mutation policy, observability, and exposed capabilities remain role-specific.

This initial service deliberately fails closed when authentication is missing and returns safe, non-sensitive MCP errors. It does not yet mint or validate JWTs itself; the next auth increment should add issuer/audience/JWKS validation or a trusted Auth Service verification call before enabling production traffic.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `MCP_GATEWAY_BIND` | `127.0.0.1:8080` | Listen address |
| `PRODUCT_API_URL` | `http://127.0.0.1:8787` | Product API base URL |
| `MCP_OPENAPI_SERVICES` | Product API document | JSON array of trusted OpenAPI service configurations |
| `MCP_REQUIRE_AUTH` | `true` | Require a Bearer token for tool calls |
| `MCP_ALLOW_MUTATIONS` | `false` | Reserved for authenticated mutation rollout |
| `MCP_DOWNSTREAM_API_KEY` | — | Internal Product API key |
| `MCP_DOWNSTREAM_CONTEXT_SECRET` | — | HMAC key for signed downstream context assertions |

## Run and verify

```sh
cargo run
curl http://127.0.0.1:8080/health
```

The `/mcp` endpoint uses MCP Streamable HTTP. MCP clients should send `initialize` with `Accept: application/json, text/event-stream`, retain the returned `mcp-session-id`, and send subsequent `tools/list` and `tools/call` requests with that session header and the user's Bearer token.

### Multi-spec OpenAPI catalog

`MCP_OPENAPI_SERVICES` is a JSON array. Each service supplies a stable `id`, a
trusted `base_url`, and exactly one spec source: HTTP `spec_url` or local
`spec_path`. The default is the Product API's OpenAPI endpoint, so existing
single-service deployments retain their configured `PRODUCT_API_URL`.

```json
[
  {"id":"product","spec_url":"http://product:8787/api-docs/openapi.json","base_url":"http://product:8787"},
  {"id":"billing","spec_path":"/etc/mcp/billing.openapi.json","base_url":"http://billing:8080"}
]
```

Each operation must opt in with `x-mcp`; unannotated OpenAPI endpoints are not
tools. Tool names are always namespaced as `<service-id>__<name>`, preventing
collisions between independent APIs. The generated input uses separate `path`,
`query`, and `body` objects, which are sent to the configured REST operation.

```yaml
x-mcp:
  name: list_invoices
  readOnly: true
  description: List invoices for the current workspace
```

The gateway uses [`rmcp`](https://crates.io/crates/rmcp)'s Streamable HTTP
transport and dynamic `ServerHandler`; it does not hand-roll JSON-RPC or MCP
session management. `rmcp-openapi` 0.31.3 is intentionally not used because it
depends on `rmcp` 1.x while this gateway uses `rmcp` 3.1.1.

## Development hooks

Install the tracked pre-push hook once per checkout:

```sh
cargo install linecheck --version 1.2.0 --locked
./scripts/install-hooks.sh
```

The hook runs `linecheck --config linecheck.yml` and rejects any checked-in Rust file over 100 lines. CI runs the same check.

## Security boundary

The gateway is fail-closed by default and now requires:

- RS256 JWT validation against configured JWKS.
- Exact issuer, audience, expiry, subject, workspace claim, and `fideslayer:read` scope validation.
- HTTP `401` with Protected Resource Metadata discovery for invalid credentials.
- Internal `MCP_DOWNSTREAM_API_KEY` and required `MCP_DOWNSTREAM_CONTEXT_SECRET` for the Product API.
- A versioned HMAC-SHA256 context assertion containing subject, workspace, epoch issuance time, and a per-request nonce.
- No unsigned principal headers or customer's original `Authorization` header forwarded downstream.
- Read-only OpenAPI operations only; mutations remain disabled by default.

The Product API must verify the internal MCP key and HMAC assertion, enforce a short acceptance window for `issued_at`, reject replayed nonces, and enforce final workspace/System ABAC. The gateway is not considered production-ready until that downstream enforcement and authenticated cross-tenant E2E are verified.

The assertion uses `v1\n{sub}\n{workspace_id}\n{issued_at}\n{nonce}` as its canonical payload and sends `x-fideslayer-context-version`, `-sub`, `-workspace-id`, `-issued-at`, `-nonce`, and `-signature` headers. Signatures are lowercase hexadecimal HMAC-SHA256 values.

Required production configuration is documented in `.env.example`. Never commit the downstream key or JWT credentials.

## Shared product MCP contract

Both client classes use the same company-owned product MCP contract:

```mermaid
flowchart LR
  Custom[User Custom Agent<br/>customer Claude / Cursor / IDE] --> Gateway[Global MCP Gateway<br/>customer auth + policy]
  UI[User-Facing Agent<br/>FidesLayer UI assistant] --> ProductMCP[Shared FidesLayer product MCP contract]
  Gateway --> ProductMCP
  ProductMCP --> API[Product API<br/>tenant/workspace/System ABAC]
  API --> Runtime[Runtime Agent<br/>short-lived Flow execution]
  API --> Evidence[Reports + Evidence Bundles]
  Runtime --> ExecMCP[Private execution MCPs<br/>browser / email / other services]
```

The shared contract owns product-domain tools and semantics. The gateway is an external boundary around that contract, not a second domain server. It authenticates the customer, carries the user context to the Product API, applies external capability/version policy, and prevents internal-only tools from appearing in customer discovery. The User-Facing Agent uses the same contract directly inside the authenticated product experience. Runtime Agents are downstream execution workers: they receive scoped run context and use private execution MCPs, not the customer gateway surface.

### Boundary rules

- **Shared:** product tool names, input schemas, result semantics, resource identifiers, and safe error meanings.
- **Internal-only:** private execution tools and service credentials; never customer-discoverable.
- **Customer-only boundary:** user authentication, tenant/workspace/System scope, rate limits, compatibility/version negotiation, and customer-safe observability.
- **Authoritative policy:** Product API remains the policy enforcement point for product resources; the gateway must not trust caller-supplied tenant or workspace identifiers.
- **Fail closed:** no token, invalid token, missing membership, disabled capability, or unsupported version must not reach a product mutation.

The gateway is a policy and compatibility boundary, not a second product data store. It must not expose internal tools, arbitrary REST/database access, raw credentials, or cross-tenant identifiers.

## Development quality gates

```sh
cargo fmt -- --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## License

Apache-2.0
