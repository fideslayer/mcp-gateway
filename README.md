# FidesLayer MCP Gateway

Customer-facing global MCP gateway for FidesLayer. It is the external boundary for customer personal agents; it is intentionally separate from the internal agent MCP and from the Product API's trusted local adapter.

## Current baseline

- `POST /mcp` — MCP JSON-RPC endpoint (`initialize`, `tools/list`, `tools/call`)
- `GET /health` — liveness endpoint
- Read-only Flow, Run, Report, and Evidence tools are exposed by default
- `Authorization: Bearer <user-token>` is required by default and forwarded to the Product API
- Mutations are disabled by default (`MCP_ALLOW_MUTATIONS=false`)
- Product authorization remains authoritative: customer authentication, tenant/workspace/System authorization, and capability policy must be enforced by the Product API before state-changing operations

This initial service deliberately fails closed when authentication is missing and returns safe, non-sensitive MCP errors. It does not yet mint or validate JWTs itself; the next auth increment should add issuer/audience/JWKS validation or a trusted Auth Service verification call before enabling production traffic.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `MCP_GATEWAY_BIND` | `127.0.0.1:8080` | Listen address |
| `PRODUCT_API_URL` | `http://127.0.0.1:8787` | Product API base URL |
| `MCP_REQUIRE_AUTH` | `true` | Require a Bearer token for tool calls |
| `MCP_ALLOW_MUTATIONS` | `false` | Reserved for authenticated mutation rollout |

## Run and verify

```sh
cargo run
curl http://127.0.0.1:8080/health
curl -X POST http://127.0.0.1:8080/mcp \
  -H 'content-type: application/json' \
  -H 'authorization: Bearer <short-lived-user-token>' \
  --data '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}'
```

## Architecture boundary

```mermaid
flowchart LR
  Client[Customer personal agent] --> Gateway[Global MCP Gateway<br/>customer auth + policy]
  Gateway --> API[Product API<br/>tenant/workspace/System ABAC]
  API --> Runtime[Runtime manager]
  API --> Evidence[Reports + Evidence Bundles]
  Internal[Internal agent MCP] -. separate trust boundary .-> Runtime
```

The gateway is a policy and compatibility boundary, not a second product data store. It must not expose internal tools, arbitrary REST/database access, raw credentials, or cross-tenant identifiers.

## Development quality gates

```sh
cargo fmt -- --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## License

Apache-2.0
