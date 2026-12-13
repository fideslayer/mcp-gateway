#!/usr/bin/env sh
# Prove the pre-push budget guard: scripts/pre-push-budget.sh fails when the
# total passes the limit and passes below it. Runs in well under a second.
set -eu
root=$(git rev-parse --show-toplevel)
budget_script="$root/scripts/pre-push-budget.sh"
tmp=$(mktemp "${TMPDIR:-/tmp}/pre-push-budget-test.XXXXXX")
trap 'rm -f "$tmp"' EXIT

printf '700 cargo nextest run --locked\n' > "$tmp"
if PRE_PUSH_BUDGET_SECONDS=600 sh "$budget_script" "$tmp" 700 >/dev/null 2>&1; then
  printf '%s\n' 'pre-push budget test failed: the guard passed above the limit' >&2
  exit 1
fi

printf '120 cargo nextest run --locked\n' > "$tmp"
PRE_PUSH_BUDGET_SECONDS=600 sh "$budget_script" "$tmp" 120 >/dev/null
printf '%s\n' 'pre-push budget guard test passed.'