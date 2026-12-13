#!/usr/bin/env sh
# Mandatory network regression gate: no live credentials or product databases.
set -eu
root=$(git rev-parse --show-toplevel)
unset $(git rev-parse --local-env-vars)
cd "$root"
python=${SIGNED_REST_PYTHON:-python3}
if [ "${1:-}" = "--help" ]; then exec "$python" scripts/signed_rest_e2e.py --help; fi
"$python" -c 'import mcp, cryptography, httpx'
: "${AUTH_SERVICE_SOURCE:?Set AUTH_SERVICE_SOURCE to the Auth Service checkout (see scripts/check-signed-rest.sh --help)}"
registry=${REGISTRY_SOURCE:-$root/openapi/contracts/registry}
: "${FLOW_BUDGET_FONT_DIR:=$registry/assets/flow-fonts}"
export FLOW_BUDGET_FONT_DIR
if [ -z "${FLOW_BUDGET_CHROMIUM:-}" ]; then
  case $(uname -s) in
    Darwin) playwright_cache="$HOME/Library/Caches/ms-playwright" ;;
    *) playwright_cache="$HOME/.cache/ms-playwright" ;;
  esac
  # Playwright names the platform folder (linux64, mac-arm64, ...), so match any.
  FLOW_BUDGET_CHROMIUM=$(ls -d "${PLAYWRIGHT_BROWSERS_PATH:-$playwright_cache}"/chromium_headless_shell-*/chrome-headless-shell-*/chrome-headless-shell 2>/dev/null | sort -V | tail -n 1)
fi
export FLOW_BUDGET_CHROMIUM
# Without these, the Registry falls back to container-only /usr/local paths and returns 500.
if [ ! -x "$FLOW_BUDGET_CHROMIUM" ]; then
  printf '%s\n' 'Set FLOW_BUDGET_CHROMIUM to a headless Chromium (npx playwright install chromium-headless-shell); the Registry needs it to check Flow layout' >&2
  exit 1
fi
if [ ! -f "$FLOW_BUDGET_FONT_DIR/sans.ttf" ]; then
  printf '%s\n' 'Set FLOW_BUDGET_FONT_DIR to a directory with sans.ttf (git submodule update --init); the Registry needs it to check Flow layout' >&2
  exit 1
fi
container=${SIGNED_REST_POSTGRES_CONTAINER:-fideslayer-signed-rest-test-$$}
owned=false
cleanup() {
  if [ "$owned" = true ]; then docker rm -fv "$container" >/dev/null; fi
}
trap cleanup EXIT HUP INT TERM
if [ -z "${SIGNED_REST_POSTGRES_CONTAINER:-}" ]; then
  docker run -d --name "$container" -e POSTGRES_USER=test -e POSTGRES_PASSWORD=test \
    -e POSTGRES_DB=test -p 127.0.0.1::5432 postgres:17-alpine >/dev/null
  owned=true
fi
ready=false
for attempt in $(seq 1 60); do
  if docker exec "$container" pg_isready -U test >/dev/null 2>&1; then ready=true; break; fi
  sleep 1
done
if [ "$ready" != true ]; then printf '%s\n' 'Disposable PostgreSQL failed readiness' >&2; exit 1; fi
cargo build --locked --manifest-path "$AUTH_SERVICE_SOURCE/Cargo.toml" --bin fideslayer-auth-service
cargo build --locked --manifest-path "$registry/Cargo.toml" --bin registry
cargo build --locked --bin fideslayer-mcp-gateway
# Cargo's target directory can be shared explicitly by callers.
auth_target=${CARGO_TARGET_DIR:-$AUTH_SERVICE_SOURCE/target}
registry_target=${CARGO_TARGET_DIR:-$registry/target}
gateway_target=${CARGO_TARGET_DIR:-$root/target}
"$python" "$root/scripts/signed_rest_e2e.py" \
  --auth-bin "$auth_target/debug/fideslayer-auth-service" \
  --registry-bin "$registry_target/debug/registry" \
  --gateway-bin "$gateway_target/debug/fideslayer-mcp-gateway" \
  --postgres-container "$container"
