#!/usr/bin/env sh
# Print the pre-push total and its three slowest steps; fail when the total
# passes the budget. The budget default is 600 seconds and can be lowered
# for tests with PRE_PUSH_BUDGET_SECONDS.
# Usage: pre-push-budget.sh <timing-file> <total-seconds>
set -eu
timing_file=${1:?usage: pre-push-budget.sh <timing-file> <total-seconds>}
total=${2:?usage: pre-push-budget.sh <timing-file> <total-seconds>}
budget=${PRE_PUSH_BUDGET_SECONDS:-600}

printf '%s\n' "pre-push total: ${total}s (budget ${budget}s)"
printf '%s\n' 'pre-push slowest steps:'
sort -rn "$timing_file" | head -3 | while read -r secs name; do
  printf '%s\n' "  ${secs}s ${name}"
done

if [ "$total" -gt "$budget" ]; then
  printf '%s\n' "pre-push over budget: ${total}s > ${budget}s" >&2
  exit 1
fi