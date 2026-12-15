# MCP Gateway TODO

This checklist tracks the remaining work before the FidesLayer customer-facing MCP gateway can be considered production-ready.

## Status baseline

Implemented in the gateway:

- `rmcp` Streamable HTTP transport.
- Read-only product tool surface.
- Default mutation deny-list.
- Bearer token validation delegated to the Auth Service (`AUTH_SERVICE_URL/v1/verify`).
- Auth Service projects a trusted subject, workspace membership, and scope/capability context for each request.
- Protected Resource Metadata endpoint.
- HTTP `401` authentication failures with OAuth resource metadata challenge.
- Internal `MCP_DOWNSTREAM_API_KEY` instead of customer Bearer-token passthrough.
- Verified principal/workspace context headers for the Product API.
- Rust source-file limit of 100 lines checked by scripts/linecheck.sh (run by hand).

The gateway is **not yet production-safe** until the remaining trust-boundary and real-client checks below pass.

## P0 — Required security and authorization work

### Auth0 OAuth integration

- [ ] Create/configure an Auth0 API resource server with identifier `https://mcp.fideslayer.com`.
- [ ] Configure Authorization Code + PKCE for supported MCP clients.
- [ ] Configure email OTP / Passwordless Universal Login for the MCP authorization flow.
- [ ] Define the initial least-privilege scope `fideslayer:read`.
- [ ] Configure Auth0 issuer, audience, JWKS, and callback URLs for production and preview environments.
- [ ] Add the required workspace claim, for example `https://fideslayer.com/workspace_id`.
- [ ] Verify the claim cannot be chosen or overridden by the MCP client.
- [ ] Verify Auth0 token audience/resource binding is exactly the gateway resource URI.
- [ ] Verify refresh-token and token-cache behavior for each supported MCP client.
- [ ] Document the supported MCP clients and their OAuth limitations.

### Real OAuth E2E proof

- [ ] Connect a supported MCP client to the public gateway URL.
- [ ] Verify the gateway returns `401` with `resource_metadata` when unauthenticated.
- [ ] Verify the client discovers the Protected Resource Metadata endpoint.
- [ ] Verify the client discovers Auth0 as the authorization server.
- [ ] Complete email OTP login in the Auth0-hosted browser flow.
- [ ] Verify the client receives an access token through Authorization Code + PKCE.
- [ ] Verify the token has the gateway audience and `fideslayer:read` scope.
- [ ] Verify authenticated `initialize` and `tools/list`.
- [ ] Verify an authenticated read-only `tools/call`.
- [ ] Verify logout/token expiry requires re-authentication.
- [ ] Verify invalid, expired, wrong-audience, wrong-issuer, missing-scope, and missing-workspace tokens are rejected.

### Product API downstream trust boundary

- [ ] Make the Product API verify `MCP_DOWNSTREAM_API_KEY` before accepting gateway context headers.
- [ ] Make the Product API reject direct external requests that attempt to spoof gateway principal headers.
- [ ] Define a versioned internal gateway-to-Product-API context contract.
- [ ] Validate `x-fideslayer-principal-sub` server-side as trusted only after internal-key verification.
- [ ] Validate `x-fideslayer-workspace-id` server-side as trusted only after internal-key verification.
- [ ] Convert the verified context into the Product API's authenticated principal model.
- [ ] Enforce final workspace/System ABAC in the Product API for every MCP tool.
- [ ] Map each read-only tool to its required product action.
- [ ] Reject cross-workspace Flow, Run, Report, and Evidence access.
- [ ] Reject access when membership/policy lookup fails or returns no decision.
- [ ] Add Product API negative tests for spoofed headers, wrong workspace, missing membership, and policy errors.
- [ ] Run an authenticated cross-tenant denial E2E through the real gateway.

### Token and credential handling

- [x] Never forward the caller bearer to owning services; verify signed identity and authoritative Auth Service decisions; reject redirects.
- [ ] Keep the internal downstream key out of logs, traces, errors, and MCP tool content.
- [x] Cover no-bearer forwarding, arbitrary-header exclusion, and redirect credential isolation.
- [ ] Decide whether startup JWKS loading is sufficient or add safe JWKS refresh on key rotation.
- [ ] Add bounded timeouts and failure behavior for JWKS retrieval.
- [ ] Consider certificate/TLS pinning or a tightly controlled issuer/JWKS allowlist where operationally appropriate.

## P1 — MCP protocol and HTTP hardening

### Protected resource and authorization metadata

- [ ] Verify Protected Resource Metadata matches the deployed canonical resource URI.
- [ ] Verify the authorization server exposes valid OAuth Authorization Server Metadata.
- [ ] Verify the Auth0 authorization endpoint, token endpoint, issuer, and PKCE support.
- [ ] Return narrowly scoped `WWW-Authenticate` challenges.
- [ ] Confirm HTTP `401` is used for authentication failures and HTTP `403` for authenticated authorization failures.
- [ ] Confirm MCP discovery and authorization behavior with every supported client.

### Stateless request and transport security

The gateway uses a stateless Streamable HTTP transport with `NeverSessionManager`; it does not issue, require, or persist `mcp-session-id` values. Session-binding, reuse, expiry, and storage work therefore does not apply to this service.

- [ ] Add request body and tool-argument size limits.
- [ ] Add per-request timeout and upstream timeout limits.
- [ ] Add maximum upstream response size limits.
- [ ] Validate `Host` and forwarded-host handling at the deployment proxy.
- [ ] Define an explicit production Origin policy where browser-origin requests are possible.
- [ ] Confirm CSRF protections for any browser-mediated session/callback surface.
- [ ] Reject unexpected HTTP methods and unsupported MCP transport behavior.

### Rate limiting and abuse prevention

- [ ] Add per-principal rate limits.
- [ ] Add per-workspace rate limits.
- [ ] Add IP-level connection/request protection at the edge.
- [ ] Add concurrency limits for upstream Product API calls.
- [ ] Add bounded retry behavior with no retry amplification.
- [ ] Define abuse responses for repeated invalid tokens and unknown tools.

## P1 — Observability and incident response

- [ ] Add request IDs and propagate them to Product API.
- [ ] Log principal subject in a privacy-safe, non-token form.
- [ ] Log workspace, tool, authorization result, denial reason category, and latency.
- [ ] Redact Authorization headers, cookies, API keys, JWTs, OTPs, and sensitive upstream payloads.
- [ ] Ensure tool errors do not expose upstream stack traces, SQL, credentials, or internal URLs.
- [ ] Add metrics for authentication failures, authorization denials, tool calls, upstream failures, rate limits, and latency.
- [ ] Add alerts for invalid-token spikes, cross-tenant denial spikes, and upstream credential failures.
- [ ] Define audit retention and access controls for security events.
- [ ] Write an incident runbook for token compromise, JWKS rotation, key rotation, and workspace-isolation failures.

## P1 — Deployment and network boundary

- [ ] Deploy behind managed TLS with the canonical MCP hostname.
- [ ] Verify DNS, edge certificate, proxy routing, and upstream reachability separately.
- [ ] Keep the Product API MCP endpoint private; do not expose it as the public customer gateway.
- [ ] Restrict Product API ingress so only the gateway/internal network can reach the MCP route.
- [ ] Store `MCP_DOWNSTREAM_API_KEY` in the deployment secret manager.
- [ ] Rotate the downstream key and document rollback behavior.
- [ ] Configure production environment variables without committing secrets.
- [ ] Add health/readiness checks that distinguish process health from JWKS/auth readiness.
- [ ] Verify graceful shutdown and session cleanup.
- [ ] Complete a real container build and runtime smoke test.
- [ ] Add deployment CI/CD with image provenance and vulnerability scanning.

## P2 — Tool policy and contract safety

- [ ] Define a central tool capability policy rather than relying only on tool-name checks.
- [ ] Map every tool to required OAuth scopes and Product API actions.
- [ ] Keep runtime-agent execution tools out of the public gateway.
- [ ] Keep service credentials and internal tools out of `tools/list`.
- [ ] Validate all tool arguments against strict schemas and maximum lengths.
- [ ] Confirm unknown tools fail closed.
- [ ] Confirm disabled/mutating tools are not callable even if requested directly.
- [ ] Document the shared product MCP contract and compatibility policy.
- [ ] Add contract tests shared by the gateway, Product API MCP adapter, and User-Facing Agent.

## P2 — Mutation rollout (do not enable yet)

- [ ] Define separate mutation scopes.
- [ ] Define explicit confirmation/consent requirements per mutation.
- [ ] Enforce Product API ABAC for each mutation.
- [ ] Add idempotency keys and replay protection.
- [ ] Add audit events with actor, workspace, System, tool, target, and decision.
- [ ] Add negative tests for unauthorized, cross-tenant, duplicate, and replayed mutations.
- [ ] Run a staged internal rollout before enabling any customer mutation.

## Definition of done

The gateway may be called production-ready only when all P0 items pass with real evidence:

- A real MCP client completes Auth0 email OTP through browser-based OAuth.
- The gateway validates the resulting audience-bound token.
- The Product API trusts only the internal gateway credential and verified context.
- Product-level workspace/System ABAC denies cross-tenant access.
- Logs and traces contain no credentials or sensitive token material.
- Rate limits, timeouts, TLS, deployment, and incident response are verified.
- Read-only tools pass authenticated allow/deny E2E tests.
- Mutations remain disabled unless their separate rollout checklist is complete.
