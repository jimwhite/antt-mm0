#!/usr/bin/env bash
set -euo pipefail
RATTLE_ROOT=${RATTLE_ROOT:?set RATTLE_ROOT to the pinned Rattle checkout}
MM0_ROOT=${MM0_ROOT:?set MM0_ROOT to the pinned MM0 checkout}
[[ $(git -C "$RATTLE_ROOT" rev-parse HEAD) == 3237c1496bb7566637d2bacf51c67d8c984d4e56 ]]
[[ $(git -C "$MM0_ROOT" rev-parse HEAD) == d2ba6e7d019bdd6134dd89b477becb7fc6e71e43 ]]
while IFS='=' read -r path expected; do
  path=${path//[[:space:]\"]/}
  expected=${expected//[[:space:]\"]/}
  [[ -n "$path" && -n "$expected" ]] || continue
  if [[ "$path" == antt/* || "$path" == rattle/* ]]; then repo=$RATTLE_ROOT; else repo=$MM0_ROOT; fi
  actual=$(git -C "$repo" rev-parse "HEAD:$path")
  [[ "$actual" == "$expected" ]] || { echo "$path: $actual != locked $expected" >&2; exit 3; }
done < <(sed -n '/^\[blobs\]/,$p' "$(dirname "$0")/../upstream.lock" | tail -n +2)
printf 'upstream commit and document blob locks verified\n'
