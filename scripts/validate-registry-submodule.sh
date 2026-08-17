#!/usr/bin/env sh
set -eu

repo_root=$(git rev-parse --show-toplevel)
submodule_path='openapi/contracts/registry'
submodule_name="$submodule_path"

branch=$(git -C "$repo_root" config --file .gitmodules --get "submodule.$submodule_name.branch" || true)
if [ "$branch" != 'main' ]; then
  printf '%s\n' "Registry submodule must explicitly track main; found: ${branch:-unset}" >&2
  exit 1
fi

submodule_root="$repo_root/$submodule_path"
if [ ! -d "$submodule_root" ]; then
  printf '%s\n' "Registry submodule is not initialized at $submodule_path" >&2
  exit 1
fi

git -C "$submodule_root" fetch --quiet origin "$branch"
pinned_commit=$(git -C "$repo_root" rev-parse "HEAD:$submodule_path")
remote_commit=$(git -C "$submodule_root" rev-parse "origin/$branch")

if [ "$pinned_commit" != "$remote_commit" ]; then
  printf '%s\n' "Registry gitlink is $pinned_commit but origin/$branch is $remote_commit; update and commit the submodule pointer before pushing." >&2
  exit 1
fi

printf '%s\n' "Registry submodule matches origin/$branch ($pinned_commit)."
