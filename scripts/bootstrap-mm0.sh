#!/usr/bin/env bash
set -euo pipefail
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
MM0_COMMIT=d2ba6e7d019bdd6134dd89b477becb7fc6e71e43
WORK=${WORK:-"$ROOT/build/mm0"}
SRC=${MM0_ROOT:-"$WORK/src"}
BIN=${MM0_BIN:-"$WORK/bin"}

if [[ ! -d "$SRC/.git" ]]; then
  mkdir -p "$(dirname "$SRC")"
  git clone --filter=blob:none https://github.com/digama0/mm0 "$SRC"
  git -C "$SRC" checkout --quiet "$MM0_COMMIT"
fi
actual=$(git -C "$SRC" rev-parse HEAD)
[[ "$actual" == "$MM0_COMMIT" ]] || {
  echo "MM0 revision $actual does not match locked $MM0_COMMIT" >&2
  exit 3
}
mkdir -p "$BIN"
TARGET=${CARGO_TARGET_DIR:-"$WORK/target"}
# Do not add NO_PARSER: target-statement comparison is part of the TCB.
gcc "$SRC/mm0-c/main.c" -std=gnu11 -O2 -Wall -o "$BIN/mm0-c"
CARGO_TARGET_DIR="$TARGET" \
  cargo build --manifest-path "$SRC/mm0-rs/Cargo.toml" --release --locked
cp "$TARGET/release/mm0-rs" "$BIN/mm0-rs"
"$BIN/mm0-rs" --version
printf 'MM0_ROOT=%s\nMM0_C=%s\nMM0_RS=%s\n' "$SRC" "$BIN/mm0-c" "$BIN/mm0-rs"
