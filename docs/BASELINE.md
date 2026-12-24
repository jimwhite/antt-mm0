# Reproducible baseline

## Locked inputs

`upstream.lock` fixes Rattle/AnTT at
`3237c1496bb7566637d2bacf51c67d8c984d4e56` and MM0 at
`d2ba6e7d019bdd6134dd89b477becb7fc6e71e43`, together with theory/export blob
IDs and the AnTT `nightly-2026-08-15` toolchain. Run
`scripts/check-upstream-lock.sh` with `RATTLE_ROOT` and `MM0_ROOT` set.

## Validated MM0 seed

With GCC 13.3.0 and Rust 1.100.1, the pinned MM1 compiler and C verifier were
built successfully. `scripts/validate-mm0.sh` compiles the pinned tutorial proof
and checks three outcomes:

- the normal `.mmb`/`.mm0` pair is accepted by the parser-enabled C verifier;
- changing the public theorem's first proof opcode to an invalid opcode is
  rejected;
- changing the target from `a -> a` to `a -> ~a` is rejected.

The same target mutation was separately observed to pass a `NO_PARSER` build.
That build is forbidden for this project. The checked-in Peano library also
verified independently (963,640-byte MMB). The probe's high-water use was small
relative to default per-declaration limits; this is not a scalability benchmark
for AnTT packages.

## Validated export baseline

The independent Rust reader parsed all 9,646 bytes and 16 items of the pinned
`vectors.file.txt` session, checked every message's SHA-256, and reproduced the
exact original bytes through its canonical encoder. The complete file is kept
under `fixtures/upstream/` with provenance and license.

The golden `id` has one universe parameter and is deliberately rejected by the
monomorphic E1 profile. The E1 source in `fixtures/e1/identity.core.antt` comes
from the separate upstream `parts.rs` monomorphic identity coverage and receives
a dedicated capture. All six adversarial integration tests pass against that
real capture, including malformed back-references, bad binders, wrong root/type,
unresolved dependencies, forged admission, and a renamed repack with recomputed
producer hashes.

## Capture build limitation on this machine

Two release builds of `antt-elab` were killed by the OOM killer on the available
7.5 GiB host, first with two jobs and then with one. A one-job debug build then
completed successfully in about 19 minutes. It produced a dedicated 5,359-byte,
eight-item E1 export with a clean trust report, and both upstream kernels accepted
the source as a differential oracle. The producer's build string is recorded in
the captured export and is not an independent-verification dependency. No claim
is made that local release-mode capture succeeded. CI uses the provided
self-hosted runner with an explicit `docker run` in the pinned Linux image from
`upstream.lock` for a release build and proves a fresh release capture. Because the producer intentionally includes
its build profile in the header, release and debug exports are separate exact
fixtures and are never normalized to pretend byte equality.

## Independently checked E1 result

The fixed source theory (`spec/e1-base-source.mm0`, 9,630 bytes) contains 45
generic schema/typing axioms and no request-specific declaration. Its flattened
form is 42,954 bytes. `scripts/validate-e1-base.sh` reproduces it byte-for-byte,
compiles the generic MM1 declarations, and verifies them independently.

For the real E1 request, the checked artifacts are:

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| `proof.mm0` | 120,147 | `670e493520b4e4c484847775ecde38e9b844c630d5a0abff047ff641fad39d38` |
| `proof.mm1` | 441,784 | Not read by `verify`; retained for reproduction |
| `proof.mmb` | 2,159,584 | `a568792a9aff665c3775279532c3038bd8a96a50f813e51a53f3220d37a4beaa` |
| `request.bin` | 5,500 | `3f3e2d8e05475cc5f51967aa8b361bd680a9c0429f2b272744e15946a1cb7846` |

Two consecutive production runs produced byte-identical `.mm0`, `.mmb`, and
request files. Verification also succeeded with `env -i`, leaving only `PATH`
and `MM0_C`: no Rattle, AnTT, MM0 source checkout, or MM1 compiler was available
to that process. `scripts/test-proof-attacks.sh` rejected an appended axiom,
a changed public raw body rejected directly by the C verifier, a truncated MMB,
a wrong root, and reuse of an existing output directory.

On the 2-vCPU, 7.5 GiB host, one measured MM1 compilation took 3.837 seconds;
independent C verification took 0.013 seconds. These are single-case
reproduction measurements, not a speedup claim. Parser-enabled C high-water
usage was: stack 5,501/65,536, heap 23,162/65,536, expression store
1,049,016/67,108,864 bytes, hypothesis stack 12/256, unification stack 9/256,
and unification heap 212/65,536.

Large byte lengths are normalized in at most 64-successor chunks using the
reviewed generic `TakeN_cast` equality-substitution rule. This avoided the
`norm_num` stack overflow observed with a naive unary 5,359 conversion; no
resource limit was increased and no trusted fast path was added.

## Rule denominator

`spec/rules.csv` is generated from the pinned `theory-index.md` by
`scripts/inventory-rules.py`. It contains 278 distinct rule/section IDs. Exactly
ten identity-only entries are `implemented`; the remaining 268 are outside E1.
Differential upstream-kernel output is a test oracle only.
