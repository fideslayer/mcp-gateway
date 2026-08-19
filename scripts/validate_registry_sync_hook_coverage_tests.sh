#!/usr/bin/env sh
set -eu

repo_root=$(git rev-parse --show-toplevel)
for hook in pre-applypatch pre-commit pre-merge-commit pre-push post-merge; do
  hook_path="$repo_root/.githooks/$hook"
  test -x "$hook_path"
  sh -n "$hook_path"
done

printf '%s\n' 'Registry synchronization hooks are installed and executable.'
