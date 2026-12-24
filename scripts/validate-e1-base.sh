#!/usr/bin/env bash
set -euo pipefail
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
: "${MM0_ROOT:?set MM0_ROOT to the pinned MM0 checkout}"
: "${MM0_C:?set MM0_C to the parser-enabled C verifier}"
: "${MM0_RS:?set MM0_RS to the pinned MM1 compiler}"
WORK="$ROOT/build/e1-base"
rm -rf "$WORK"
mkdir -p "$WORK"
cp "$MM0_ROOT/examples"/{peano.mm0,peano.mm1,peano_hex.mm0,peano_hex.mm1} "$WORK/"
cp "$ROOT/spec/e1-base-source.mm0" "$WORK/"
cp "$ROOT/mm1/e1-base.mm1" "$WORK/"
(
  cd "$WORK"
  "$MM0_RS" join e1-base-source.mm0 e1-base.mm0
  "$MM0_RS" compile -W e1-base.mm1 e1-base.mmb
)
cmp "$WORK/e1-base.mm0" "$ROOT/spec/e1-base.mm0"
"$MM0_C" "$WORK/e1-base.mmb" < "$WORK/e1-base.mm0"
! grep -Eq 'request_valid|e1_request|e1_export|sorry' "$ROOT/spec/e1-base.mm0"
printf 'fixed E1 base reproduced and verified; no request-specific declarations\n'
