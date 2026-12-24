#!/usr/bin/env bash
# Run the complete milestone-A gate inside the pinned Linux CI image.
set -euo pipefail
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-1}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/tmp/antt-mm0-target}
case "$CARGO_TARGET_DIR" in
  /*) ;;
  *) export CARGO_TARGET_DIR="$ROOT/$CARGO_TARGET_DIR" ;;
esac
export RATTLE_ROOT="$ROOT/.ci/rattle"
export MM0_ROOT="$ROOT/.ci/mm0"
export MM0_BIN="$ROOT/.ci/mm0-bin"
export MM0_C="$MM0_BIN/mm0-c"
export MM0_RS="$MM0_BIN/mm0-rs"
export ANTT_EXPORT="$CARGO_TARGET_DIR/release/antt-export"
export ANTT_CORE="$CARGO_TARGET_DIR/release/antt-core"
export MATCH_FIXTURES=0

[[ $(uname -s) == Linux ]] || { echo 'ci-linux.sh must run inside Linux Docker' >&2; exit 4; }
rm -rf .ci /tmp/antt-mm0-target
mkdir -p .ci

rustup toolchain install nightly-2026-08-15 --profile minimal
rustup component add clippy rustfmt

git clone --filter=blob:none https://github.com/anthropics/rattle "$RATTLE_ROOT"
git -C "$RATTLE_ROOT" checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
git clone --filter=blob:none https://github.com/digama0/mm0 "$MM0_ROOT"
git -C "$MM0_ROOT" checkout d2ba6e7d019bdd6134dd89b477becb7fc6e71e43

scripts/check-upstream-lock.sh
scripts/inventory-rules.py --rattle "$RATTLE_ROOT" --output /tmp/rules.csv --implemented
cmp /tmp/rules.csv spec/rules.csv

cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-docs.py

scripts/bootstrap-mm0.sh
scripts/validate-mm0.sh

cd "$RATTLE_ROOT/antt"
cargo +nightly-2026-08-15 build --release --locked -p antt-export -p antt-core -p antt
cd "$ROOT"

scripts/capture-e1.sh
scripts/diff-e1.sh
scripts/validate-e1-base.sh

PACKAGE="$ROOT/build/e1-capture/package" REQUEST="$ROOT/build/e1-capture/request.bin" \
  OUT="$ROOT/build/e1-proof" scripts/prove-e1.sh
PACKAGE="$ROOT/build/e1-capture/package" REQUEST="$ROOT/build/e1-capture/request.bin" \
  PROOF="$ROOT/build/e1-proof" scripts/test-proof-attacks.sh
cargo run --locked -- inspect --proof build/e1-proof --show-assumptions --show-rule-coverage

printf 'Linux container milestone-A gate passed: release capture, both kernels, fixed base, fresh MM0 proof, and attacks\n'
