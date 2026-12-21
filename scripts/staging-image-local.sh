#!/usr/bin/env sh
# Local stand-in for the staging image push in .github/workflows/staging-image.yml.
# Builds the repo Dockerfile and pushes it to a throwaway registry:2 on localhost.
# It does not touch GCP, GHCR or OIDC. Usage: sh scripts/staging-image-local.sh [--dry-run]
set -eu

dry_run=0
if [ "${1:-}" = "--dry-run" ]; then dry_run=1; fi

root=$(git rev-parse --show-toplevel)
cd "$root"
port=${STAGING_LOCAL_PORT:-5055}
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
trap cleanup EXIT

# Same Dockerfile and context as the workflow. Classic docker build, not buildx.
run docker build -f Dockerfile -t "$image" .
run docker run -d --rm --name "$name" -p "127.0.0.1:$port:5000" registry:2

if [ "$dry_run" = 0 ]; then
  i=0
  until curl -fsS "http://127.0.0.1:$port/v2/" >/dev/null 2>&1; do
    i=$((i + 1))
    if [ "$i" -ge 30 ]; then printf '%s\n' "registry on port $port did not start" >&2; exit 1; fi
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
if ! docker push "$image" >"$push_log" 2>&1; then cat "$push_log" >&2; exit 1; fi
cat "$push_log"
digest=$(sed -n 's/.*digest: \(sha256:[0-9a-f]*\).*/\1/p' "$push_log" | tail -n 1)
if [ -z "$digest" ]; then printf '%s\n' "push did not report a digest" >&2; exit 1; fi
printf 'pushed %s digest %s\n' "$image" "$digest"
