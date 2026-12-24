#!/usr/bin/env bash
set -euo pipefail
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
RATTLE_ROOT=${RATTLE_ROOT:?set RATTLE_ROOT to the pinned Rattle checkout}
[[ $(git -C "$RATTLE_ROOT" rev-parse HEAD) == 3237c1496bb7566637d2bacf51c67d8c984d4e56 ]]
ANTT_EXPORT=${ANTT_EXPORT:-"$RATTLE_ROOT/antt/target/release/antt-export"}
[[ -x "$ANTT_EXPORT" ]] || { echo "missing $ANTT_EXPORT; build antt-export first" >&2; exit 5; }
WORK="$ROOT/build/e1-capture"
rm -rf "$WORK"
mkdir -p "$WORK"
cp "$ROOT/fixtures/e1/identity.core.antt" "$WORK/identity.core.antt"
(
  cd "$WORK"
  "$ANTT_EXPORT" -o identity.export identity.core.antt
)
cargo run --locked --manifest-path "$ROOT/Cargo.toml" -- \
  capture --format antt-export --input "$WORK/identity.export" --output "$WORK/package"
cp "$ROOT/fixtures/e1/identity.core.antt" "$WORK/package/source.core.antt"
cargo run --locked --manifest-path "$ROOT/Cargo.toml" -- \
  request --package "$WORK/package" --root id --item-number 7 --output "$WORK/request.bin"
if [[ ${UPDATE_FIXTURES:-0} == 1 ]]; then
  rm -rf "$ROOT/fixtures/e1/package"
  cp -a "$WORK/package" "$ROOT/fixtures/e1/package"
  cp "$WORK/request.bin" "$ROOT/fixtures/e1/request.bin"
  echo 'updated checked-in E1 capture and request'
elif [[ ${MATCH_FIXTURES:-1} == 1 ]]; then
  cmp "$WORK/package/export.bin" "$ROOT/fixtures/e1/package/export.bin"
  cmp "$WORK/request.bin" "$ROOT/fixtures/e1/request.bin"
  echo 'fresh E1 capture matches checked-in bytes'
else
  echo 'generated a fresh capture; producer build provenance may differ from checked fixtures'
fi
