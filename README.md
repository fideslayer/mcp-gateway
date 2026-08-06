# FidesLayer MCP Gateway

Customer-facing global MCP gateway for FidesLayer. It is the external boundary for customer personal agents. It is not a second product MCP: internal and external agents use the same approved FidesLayer product MCP contract, while this service provides the external authentication, authorization, compatibility, and capability boundary.

## Current baseline

- `POST /mcp` — MCP JSON-RPC endpoint (`initialize`, `tools/list`, `tools/call`)
- `GET /health` — liveness endpoint
- Read-only Flow, Run, Report, and Evidence tools are exposed by default
- `Authorization: Bearer <user-token>` is required by default and forwarded to the Product API
- Mutations are disabled by default (`MCP_ALLOW_MUTATIONS=false`)
- Product authorization remains authoritative: customer authentication, tenant/workspace/System authorization, and capability policy must be enforced by the Product API before state-changing operations
- The gateway must preserve the shared product MCP tool names, schemas, semantics, and error contract; it must not invent a parallel customer-only domain model

The internal FidesLayer agent and a customer's personal agent are different client roles, not different product contracts. The internal agent may use additional private MCP servers for execution capabilities such as browser or email access. The personal agent reaches the approved company MCP capabilities through this gateway. Both paths must converge on the same product-owned domain operations, while credentials, tenant scope, mutation policy, observability, and exposed capabilities remain role-specific.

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

## Shared product MCP contract

Both client classes use the same company-owned product MCP contract:

```mermaid
flowchart LR
  Internal[Internal FidesLayer agent] --> ProductMCP[Shared FidesLayer product MCP contract]
  Personal[Customer personal agent] --> Gateway[Global MCP Gateway<br/>customer auth + policy]
  Gateway --> ProductMCP
  ProductMCP --> API[Product API<br/>tenant/workspace/System ABAC]
  API --> Runtime[Runtime manager]
  API --> Evidence[Reports + Evidence Bundles]
  Internal -. private execution MCPs<br/>browser / email / other services .-> InternalTools[Internal capabilities]
```

The shared contract owns product-domain tools and semantics. The gateway is an external boundary around that contract, not a second domain server. It authenticates the customer, carries the user context to the Product API, applies external capability/version policy, and prevents internal-only tools from appearing in customer discovery. The internal agent may have a broader private tool set for executing runs, but it must use the same product MCP definitions for product operations.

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
