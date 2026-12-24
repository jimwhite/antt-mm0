# E1 monomorphic identity capture

The source is the monomorphic identity shape covered by upstream
`antt/crates/antt-export/tests/parts.rs` (Copyright 2026 Anthropic PBC,
Apache-2.0; see `fixtures/upstream/LICENSE`). It is not the universe-polymorphic
`id` in upstream's golden `vectors.rs`.

## Pinned capture

Captured from Rattle commit
`3237c1496bb7566637d2bacf51c67d8c984d4e56` using the pinned
`nightly-2026-08-15` one-job debug build:

```sh
cd build/e1-capture
cp ../../fixtures/e1/identity.core.antt .
"$RATTLE_ROOT/antt/target/debug/antt-export" \
  -o identity.export identity.core.antt
# antt-export: identity.export: 8 items, 5359 bytes; trust report clean
```

The package was then created with `antt-mm0 capture`, `source.core.antt` was
added as untrusted differential provenance, and the caller request was created
explicitly with root `id`, item 7, profile 1, and strict policy 0.

| Artifact | Bytes | SHA-256 (provenance only) |
|---|---:|---|
| `package/export.bin` | 5,359 | `64362a35002f9e5293878484d773100b7f1b1f37029dea731b73b7a2a010b6bb` |
| `request.bin` | 5,500 | `3f3e2d8e05475cc5f51967aa8b361bd680a9c0429f2b272744e15946a1cb7846` |

The selected raw type is `Pi(Type 0, Pi(Var 0, Var 1))`; the body is
`Lam(Lam(Var 0))`. Admission is 1, there are no level parameters or mentions,
and the export contains only the seven built-in definitions followed by `id`.

`tests/e1_attacks.rs` derives malformed, wrong-binder, wrong-type,
wrong-root/dependency, forged-admission, and renamed/rehashed-repack cases from
these exact bytes. Producer hashes are recomputed for semantic attacks so they
remain valid at the container/digest layer.

A release producer emits a different build string. CI therefore generates and
proves a fresh release capture rather than normalizing this debug fixture.

## Checked proof bundle

`proof/` contains the exact request, fixed-theory-plus-request `proof.mm0`, the
independently verified `proof.mmb`, reproduction-only MM1/support sources, and a
manifest. The copied Peano sources come from the pinned MM0 revision and retain
their CC0 terms in `proof/LICENSE.txt`. Verify without Rattle, AnTT, or MM1:

```sh
MM0_C=/path/to/mm0-c cargo run --locked -- verify \
  --request fixtures/e1/request.bin --proof fixtures/e1/proof
```

The MMB is 2,159,584 bytes with SHA-256
`a568792a9aff665c3775279532c3038bd8a96a50f813e51a53f3220d37a4beaa`.
`proof.mm0` has SHA-256
`670e493520b4e4c484847775ecde38e9b844c630d5a0abff047ff641fad39d38`.
`UPDATE_FIXTURES=1 scripts/prove-e1.sh` regenerates this directory; a following
plain `scripts/prove-e1.sh` checks byte-for-byte reproduction.
