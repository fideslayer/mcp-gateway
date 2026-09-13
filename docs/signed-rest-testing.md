# Signed REST regression delivery gate

`.githooks/pre-push` always runs `sh scripts/check-signed-rest.sh`. It fails closed
if prerequisites are absent; do not skip hooks. CI can run the same command after
checking out the repositories. Registry GitHub Actions need not be enabled.

## Portable prerequisites

- Rust/Cargo and repository-native nextest/linecheck tools.
- Docker with permission to start `postgres:17-alpine` (or a disposable PostgreSQL
  container explicitly named with `test`, with POSTGRES_USER/PASSWORD/DB and a
  loopback published port).
- Python 3.11+ virtual environment, independent of any agent installation:
  `python3.12 -m venv .venv-signed-rest` then
  `.venv-signed-rest/bin/pip install -r scripts/signed-rest-requirements.txt`.
- Initialized Registry contract submodule (`git submodule update --init`).
- A checkout of Auth Service including `/v1/service/workspace-actions/check`
  (merged revision `d68bd68358537724237b669eb087fff83c64ff20` or a successor).
  Set `AUTH_SERVICE_SOURCE` to that checkout. Set `SIGNED_REST_PYTHON` to your
  virtual environment's absolute Python path. No developer-specific paths are
  embedded in the gate. `REGISTRY_SOURCE` can select a candidate Registry checkout
  for cross-repository pre-merge verification; default is the contract submodule.

```sh
AUTH_SERVICE_SOURCE=/absolute/path/auth-service \
SIGNED_REST_PYTHON="$PWD/.venv-signed-rest/bin/python" \
sh scripts/check-signed-rest.sh
```

The gate builds all three real binaries from the chosen sources, starts fresh
PostgreSQL by default, creates random isolated databases and a temporary RSA JWT
and JWKS, starts services on ephemeral loopback ports, then calls the authenticated
MCP generated REST tools. A transparent loopback observer forwards actual Registry
responses and asserts that no Authorization header crosses that boundary; it does
not replace Registry or Auth Service with fixtures. It never loads application credentials. Cleanup stops
test processes, drops only the generated test databases and removes only the
container it created. `SIGNED_REST_POSTGRES_CONTAINER` reuses an explicitly named
disposable test container without removing it. The selected source revisions are
part of delivery evidence; this is not a mocked authorization test.

Coverage: real Auth subject/membership, unchanged bearer export, generated export
and system creation, Flow instructions round-trip, canonical export import-plan,
missing/wrong internal key, missing/tampered/expired signature, malformed bearer
no-downgrade, workspace mismatch, nonmember and wrong Auth service key. Every
rejected write is followed by an unchanged-export assertion. Auth and Registry
unit suites separately protect owner/member/archived authorization and signature
edge cases. No finite suite proves regressions impossible.

For red evidence only, run `scripts/signed_rest_e2e.py --help` and pass a pre-fix
Registry binary with `--expect-red`; it requires both generated tool failure and
an actual signed REST HTTP 401. The pre-push gate never uses red mode.

## Bundle compatibility

Registry's canonical bundle version is the string `"2.0.0"`, and Flow definitions
use `instructions`, not the retired `skill`. The synchronized contract advertises
those exact fields. Numeric legacy `version: 2` is not canonical and is not silently
converted; callers must explicitly migrate a copy before planning. This change
does not rewrite or import existing user bundles. Import-plan is non-mutating.
