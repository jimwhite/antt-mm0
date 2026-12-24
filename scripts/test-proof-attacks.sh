#!/usr/bin/env bash
set -euo pipefail
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
PROOF=${PROOF:-"$ROOT/build/e1-proof"}
REQUEST=${REQUEST:-"$ROOT/fixtures/e1/request.bin"}
PACKAGE=${PACKAGE:-"$ROOT/fixtures/e1/package"}
: "${MM0_C:?set MM0_C to the parser-enabled C verifier}"
TARGET_DIR=${CARGO_TARGET_DIR:-"$ROOT/target"}
BIN="$TARGET_DIR/debug/antt-mm0"
WORK="$ROOT/build/e1-proof-attacks"
rm -rf "$WORK"
mkdir -p "$WORK"
cp -a "$PROOF" "$WORK/injected"
printf '\naxiom producer_escape: $ T. $;\n' >> "$WORK/injected/proof.mm0"
set +e
MM0_C="$MM0_C" "$BIN" verify --request "$REQUEST" --proof "$WORK/injected" >"$WORK/injected.log" 2>&1
status=$?
set -e
[[ $status == 3 ]] || { cat "$WORK/injected.log"; echo "spec injection: expected status 3, got $status" >&2; exit 3; }

cp "$PROOF/proof.mm0" "$WORK/wrong-target.mm0"
python3 - "$WORK/wrong-target.mm0" <<'PY'
from pathlib import Path
import sys
p = Path(sys.argv[1])
s = p.read_text()
old = 'rlambda (rlambda (rvar iz))'
assert s.count(old) == 1
p.write_text(s.replace(old, 'rlambda (rlambda (rvar (isuc iz)))'))
PY
set +e
"$MM0_C" "$PROOF/proof.mmb" < "$WORK/wrong-target.mm0" >"$WORK/wrong-target.log" 2>&1
status=$?
set -e
[[ $status != 0 ]] || { echo 'wrong public target was accepted by MM0' >&2; exit 3; }

cp -a "$PROOF" "$WORK/truncated"
python3 - "$WORK/truncated/proof.mmb" <<'PY'
from pathlib import Path
import sys
p = Path(sys.argv[1])
data = p.read_bytes()
assert len(data) > 100
p.write_bytes(data[:len(data)//2])
PY
set +e
MM0_C="$MM0_C" "$BIN" verify --request "$REQUEST" --proof "$WORK/truncated" >"$WORK/truncated.log" 2>&1
status=$?
set -e
[[ $status == 3 ]] || { cat "$WORK/truncated.log"; echo "truncated MMB: expected status 3, got $status" >&2; exit 3; }

cp "$REQUEST" "$WORK/wrong-root.bin"
python3 - "$WORK/wrong-root.bin" <<'PY'
from pathlib import Path
import sys
p = Path(sys.argv[1])
data = bytearray(p.read_bytes())
assert data[34:36] == b'id'
data[34:36] = b'xx'
p.write_bytes(data)
PY
set +e
MM0_C="$MM0_C" "$BIN" verify --request "$WORK/wrong-root.bin" --proof "$PROOF" >"$WORK/wrong-root.log" 2>&1
status=$?
set -e
[[ $status == 5 ]] || { cat "$WORK/wrong-root.log"; echo "wrong root: expected status 5, got $status" >&2; exit 3; }

set +e
MM0_C="$MM0_C" "$BIN" prove --package "$PACKAGE" \
  --request "$REQUEST" --profile e1 -o "$PROOF" >"$WORK/stale.log" 2>&1
status=$?
set -e
[[ $status == 3 ]] || { cat "$WORK/stale.log"; echo "stale output: expected status 3, got $status" >&2; exit 3; }
printf 'proof attacks: injected axiom, wrong public target, truncated MMB, wrong root, and stale output rejected\n'
