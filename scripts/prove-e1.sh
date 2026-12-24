#!/usr/bin/env bash
set -euo pipefail
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
: "${MM0_ROOT:?set MM0_ROOT to the pinned MM0 checkout}"
: "${MM0_C:?set MM0_C to the parser-enabled C verifier}"
: "${MM0_RS:?set MM0_RS to the pinned MM1 compiler}"
export MM0_ROOT MM0_C MM0_RS
PACKAGE=${PACKAGE:-"$ROOT/fixtures/e1/package"}
REQUEST=${REQUEST:-"$ROOT/fixtures/e1/request.bin"}
OUT=${OUT:-"$ROOT/build/e1-proof"}
rm -rf "$OUT"
cargo build --locked --manifest-path "$ROOT/Cargo.toml"
cargo run --locked --manifest-path "$ROOT/Cargo.toml" -- \
  prove --package "$PACKAGE" --request "$REQUEST" --profile e1 -o "$OUT"
# Simulate a verifier host with no producer/compiler environment.
TARGET_DIR=${CARGO_TARGET_DIR:-"$ROOT/target"}
env -i PATH=/usr/local/bin:/usr/bin:/bin MM0_C="$MM0_C" \
  "$TARGET_DIR/debug/antt-mm0" verify --request "$REQUEST" --proof "$OUT"
if [[ ${UPDATE_FIXTURES:-0} == 1 ]]; then
  rm -rf "$ROOT/fixtures/e1/proof"
  cp -a "$OUT" "$ROOT/fixtures/e1/proof"
  echo 'updated checked-in E1 proof bundle'
elif [[ ${MATCH_FIXTURES:-1} == 1 && -d "$ROOT/fixtures/e1/proof" ]]; then
  cmp "$OUT/proof.mm0" "$ROOT/fixtures/e1/proof/proof.mm0"
  cmp "$OUT/proof.mmb" "$ROOT/fixtures/e1/proof/proof.mmb"
  cmp "$OUT/request.bin" "$ROOT/fixtures/e1/proof/request.bin"
  cmp "$OUT/LICENSE.txt" "$ROOT/fixtures/e1/proof/LICENSE.txt"
  echo 'fresh proof matches checked-in proof bundle'
fi
