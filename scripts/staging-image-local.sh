#!/usr/bin/env sh
# Local stand-in for the staging image push in .github/workflows/staging-image.yml.
# Builds the repo Dockerfile and pushes it to a throwaway registry:2 on localhost.
# It does not touch GCP, GHCR or OIDC. Usage: sh scripts/staging-image-local.sh [--dry-run]
set -eu

# Every failure message ends with a run code, so a person can find the log of this run.
run_code=$(date -u +%s)-$$
fail() { printf '%s (run code %s)\n' "$1" "$run_code" >&2; exit "$2"; }

dry_run=0
case "${1:-}" in
  "") ;;
  --dry-run) dry_run=1 ;;
  *) fail "unknown argument: $1" 2 ;;
esac

root=$(git rev-parse --show-toplevel)
cd "$root"
# The Dockerfile builds openapi/contracts/registry; an empty or stale submodule gives another image.
# Capture the status in a variable: a failing git call inside case would not stop set -e.
submodule_status=$(git submodule status -- openapi/contracts/registry) || {
  fail "git submodule status failed for openapi/contracts/registry" 1; }
case "$submodule_status" in
  " "*) ;;
  "") fail "openapi/contracts/registry is not a submodule in this checkout" 1 ;;
  *)
    # A dry run only prints commands, so a fresh clone may still run it.
    msg="submodule openapi/contracts/registry is not at its pinned commit; run git submodule update --init"
    if [ "$dry_run" = 1 ]; then printf '%s\n' "warning: $msg" >&2; else fail "$msg" 1; fi
    ;;
esac
if [ -n "$(git status --porcelain)" ]; then
  printf '%s\n' "warning: uncommitted changes are built, not a clean checkout of HEAD" >&2
fi
port=${STAGING_LOCAL_PORT:-5055}
# Digits only, no leading zero, 1 to 65535: docker would reject anything else later, with a worse message.
case "$port" in
  ''|*[!0-9]*|0*) fail "STAGING_LOCAL_PORT must be a port number from 1 to 65535: $port" 2 ;;
esac
if [ "${#port}" -gt 5 ] || [ "$port" -gt 65535 ]; then
  fail "STAGING_LOCAL_PORT must be a port number from 1 to 65535: $port" 2
fi
if [ "$dry_run" = 0 ] && ! command -v curl >/dev/null 2>&1; then
  fail "curl is needed to wait for the registry; install it or use --dry-run" 1
fi
name="staging-image-local-$$"
image="localhost:$port/mcp-gateway:develop-local"

# Print the command in dry-run mode, run it otherwise.
run() {
  if [ "$dry_run" = 1 ]; then printf '+ %s\n' "$*"; return 0; fi
  "$@"
}

cleanup() {
  if [ "$dry_run" = 1 ]; then run docker rm -f "$name"; return 0; fi
  docker rm -f "$name" >/dev/null 2>&1 || true
}
# Signals exit through EXIT, so the registry container is removed on Ctrl-C too.
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Same Dockerfile and context as the workflow. Classic docker build, not buildx.
run docker build -f Dockerfile -t "$image" .
run docker run -d --rm --name "$name" -p "127.0.0.1:$port:5000" registry:2

if [ "$dry_run" = 0 ]; then
  i=0
  until curl -fsS "http://127.0.0.1:$port/v2/" >/dev/null 2>&1; do
    i=$((i + 1))
    if [ "$i" -ge 30 ]; then fail "registry on port $port did not start" 1; fi
    sleep 1
  done
fi

if [ "$dry_run" = 1 ]; then
  run docker push "$image"
  exit 0
fi

push_log=$(mktemp)
trap 'cleanup; rm -f "$push_log"' EXIT
# Keep the push output in a file: a pipe would hide a failed push from set -e.
if ! docker push "$image" >"$push_log" 2>&1; then cat "$push_log" >&2; fail "docker push failed" 1; fi
cat "$push_log"
digest=$(sed -n 's/.*digest: \(sha256:[0-9a-f]*\).*/\1/p' "$push_log" | tail -n 1)
if [ -z "$digest" ]; then fail "push did not report a digest" 1; fi
printf 'pushed %s digest %s\n' "$image" "$digest"
