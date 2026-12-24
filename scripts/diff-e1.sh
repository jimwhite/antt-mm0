#!/usr/bin/env bash
set -euo pipefail
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
RATTLE_ROOT=${RATTLE_ROOT:?set RATTLE_ROOT to the pinned Rattle checkout}
export ANTT_CORE=${ANTT_CORE:-"$RATTLE_ROOT/antt/target/debug/antt-core"}
REPORT=${REPORT:-"$ROOT/build/e1-differential.txt"}
mkdir -p "$(dirname "$REPORT")"
rm -f "$REPORT"
cargo run --locked --manifest-path "$ROOT/Cargo.toml" -- \
  diff --package "$ROOT/fixtures/e1/package" --reference both --report "$REPORT"
