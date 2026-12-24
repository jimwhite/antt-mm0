#!/usr/bin/env bash
set -euo pipefail
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
SRC=${MM0_ROOT:-"$ROOT/build/mm0/src"}
BIN=${MM0_BIN:-"$ROOT/build/mm0/bin"}
MM0_C=${MM0_C:-"$BIN/mm0-c"}
MM0_RS=${MM0_RS:-"$BIN/mm0-rs"}
WORK=${WORK:-"$ROOT/build/mm0-smoke"}
rm -rf "$WORK"
mkdir -p "$WORK"
cp "$SRC/examples/tutorial/02-mm0-intro.mm0" "$WORK/good.mm0"
cp "$SRC/examples/tutorial/03-mm1-intro.mm1" "$WORK/good.mm1"
"$MM0_RS" compile -W "$WORK/good.mm1" "$WORK/good.mmb"
"$MM0_C" "$WORK/good.mmb" < "$WORK/good.mm0"

python3 - "$WORK" <<'PY'
from pathlib import Path
import sys
w = Path(sys.argv[1])
b = bytearray((w/'good.mmb').read_bytes())
# This offset is checked against the pinned tutorial artifact, not searched in the index.
assert b[0x381] == 0x12, 'unexpected pinned tutorial MMB layout'
b[0x381] = 0x3f
(w/'corrupt.mmb').write_bytes(b)
s = (w/'good.mm0').read_text()
old = 'theorem id (a: wff): $ a -> a $;'
assert s.count(old) == 1
(w/'mutated.mm0').write_text(s.replace(old, 'theorem id (a: wff): $ a -> ~a $;'))
PY

if "$MM0_C" "$WORK/corrupt.mmb" < "$WORK/good.mm0" >"$WORK/corrupt.log" 2>&1; then
  echo 'corrupt MMB was accepted' >&2; exit 3
fi
if "$MM0_C" "$WORK/good.mmb" < "$WORK/mutated.mm0" >"$WORK/mutated.log" 2>&1; then
  echo 'mutated target was accepted; parser may be disabled' >&2; exit 3
fi
printf 'MM0 smoke: good proof accepted; corrupt MMB and mutated target rejected\n'
