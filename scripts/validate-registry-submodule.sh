#!/usr/bin/env sh
set -eu

repo_root=$(git rev-parse --show-toplevel)
# Hooks export these variables for the superproject. Clear them before invoking
# Git in the Registry submodule, otherwise its commands resolve incorrectly.
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
submodule_path='openapi/contracts/registry'
submodule_name="$submodule_path"

branch=$(git -C "$repo_root" config --file .gitmodules --get "submodule.$submodule_name.branch" || true)
if [ "$branch" != 'main' ]; then
  printf '%s\n' "Registry submodule must explicitly track main; found: ${branch:-unset}" >&2
  exit 1
fi

submodule_root="$repo_root/$submodule_path"
if [ ! -e "$submodule_root/.git" ]; then
  printf '%s\n' "Registry submodule is not initialized at $submodule_path" >&2
  exit 1
fi

git -C "$submodule_root" fetch --quiet origin "$branch"
# Resolve the index gitlink so pre-commit can validate a staged Registry update
# before that update becomes HEAD. Outside a commit, the index matches HEAD.
pinned_commit=$(git -C "$repo_root" rev-parse ":$submodule_path")
remote_commit=$(git -C "$submodule_root" rev-parse "origin/$branch")

if [ "$pinned_commit" != "$remote_commit" ]; then
  printf '%s\n' "Registry gitlink is $pinned_commit but origin/$branch is $remote_commit; update and commit the submodule pointer before pushing." >&2
  exit 1
fi

printf '%s\n' "Registry submodule matches origin/$branch ($pinned_commit)."
