#!/usr/bin/env sh
set -eu

repo_root=$(git rev-parse --show-toplevel)
for hook in pre-applypatch pre-commit pre-merge-commit pre-push post-merge; do
  hook_path="$repo_root/.githooks/$hook"
  test -x "$hook_path"
  sh -n "$hook_path"
  case "$hook" in
    pre-push) grep -Fq "git rev-parse --local-env-vars" "$hook_path" ;;
  esac
done

grep -Fq "git rev-parse --local-env-vars" "$repo_root/scripts/validate-registry-submodule.sh"

printf '%s\n' 'Registry synchronization hooks are installed and executable.'
