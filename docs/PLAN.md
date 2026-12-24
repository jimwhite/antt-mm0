# Rattle / AnTT independent MM0 checker

## Review of the proposed plan

The proposed architecture is sound in its central distinction: upstream AnTT and
Rattle are untrusted evidence producers, while a fixed MM0 theory and an
independent MM0 verifier decide the exact requested claim. The assurance labels,
request binding, adversarial tests, and separation of logical features from
checker acceleration are retained.

Phases 0--2 are too broad for one first implementation unit. A full
dependent/universe conversion checker is not a prerequisite for learning whether
the export encoding and MM0 proof generation work. Conversely, a direct MM0
translation of one typing derivation is not coverage of the dependent theory.

The following constraints are explicit:

1. **Fixed theory, generated claim.** Reviewed MM0 declarations are fixed. A
   proof generator may generate a claim containing the caller's exact request
   bytes, but may not add axioms, definitions, or logical rules. Verification
   compares the complete specification with the independently reconstructed
   fixed-theory-plus-request specification.
2. **Exact bytes before hashes.** The initial request is self-contained and
   includes the expected export bytes and judgment. Digests are diagnostics and
   cache keys only. Acceptance does not rely on collision resistance.
3. **MM0 is the checker.** Rust performs bounded capture, request/package I/O,
   proof generation, and orchestration. It is not a second trusted kernel. A
   successful verification requires the independent MM0 C verifier, with its
   specification parser enabled, to accept the proof of that exact request.
4. **Deep binding.** AnTT variables use de Bruijn indices in the embedded raw
   syntax. MM0 binders are not used as AnTT binders.
5. **Small honest profile.** The first profile covers only rules needed by the
   closed identity fixture. Unsupported declarations, dependencies, admissions,
   and rules are non-success. There is no general Lean translation, proof
   search, WASM frontend, MIR, or ELF claim in this cycle.
6. **Producer independence.** Once captured, verification needs only the
   request, proof bundle, pinned MM0 verifier, and this CLI. Rattle, AnTT, Lean,
   caches, and network access are not verification dependencies.

## Milestone A, refined

### A0 -- Reproducible baseline

- Pin Rattle/AnTT and MM0 commits, specification blob IDs, format versions, and
  toolchain fingerprints in `upstream.lock`.
- Inventory upstream rules as `implemented`, `planned`, `unsupported`, or
  `disputed`; absence of an implementation is never counted as coverage.
- Build the MM0 C verifier without `NO_PARSER`; accept a known-good proof and
  reject both a corrupt MMB and a changed claim.
- Capture an actual upstream identity export, not only a locally invented term.
  The pinned golden vector is universe-polymorphic; our monomorphic E1 source is
  based on the separate `parts.rs` coverage and gets a dedicated capture.

### A1 -- E1 vertical slice (this implementation cycle)

**Status: complete for the selected identity item.** The checked-in real capture
and proof reproduce byte-for-byte; parser-enabled MM0 accepts the exact request
in a scrubbed environment; specification injection, truncated proof, wrong
root, and all semantic repackaging attacks are rejected. See `docs/BASELINE.md`
for measurements and `fixtures/e1/proof/` for the artifact.

- Decode the bounded export subset needed by the selected closed identity. Parse
  the container structurally, but check only the requested dependency closure.
- Represent exact request bytes, raw terms, annotated terms, erasure, contexts,
  and minimal derivability rules in MM0.
- Generate an MM1 proof of the concrete request and compile it to `.mm0` plus
  `.mmb`; independently verify it and reconstruct the specification from the
  reviewed theory and external request.
- Provide `capture`, `prove`, `verify`, and `inspect` commands with distinct
  exit statuses. `diff` is a differential test convenience, never an assurance
  argument.
- Require positive acceptance and rejection of malformed backreferences, bad
  binders, wrong roots, wrong types, unresolved dependencies, and forged
  admissions. Include a well-formed repackaging attack, not just corruption.

A1 earns the narrow **DERIVATION (E1 profile)** label for the identity fixture
only. It does not establish full Phase-2 dependent type theory, cubical rules,
semantic consistency, MIR/refinement, executable behavior, or correctness of the
checker executable.

### A2 -- Dependent functions, substitution, and universes

After the encoding and trust boundary review, add general dependent application,
substitution/weakening lemmas, conversion witnesses, universe instantiation and
constraints, and the polymorphic/dependent E2 fixtures. Every new rule needs a
specification link, a checked derivability justification, and positive and
negative tests. A2 is not claimed by A1.

## Later milestones

The later roadmap remains B: real AnTT library closure (cubical, signatures,
sealing, native extensions, accelerated C-level checkers); C: exact Rattle MIR;
D: exact executable bytes; E: larger workloads; F: portable and verified checker
runtime plus separately reviewed semantic metatheory. Feature coverage and
computational acceleration remain orthogonal. No faster checker is accepted as a
new logical rule, and no execution test upgrades an assurance label.

## First-review artifacts

- `upstream.lock` and `spec/rules.csv`: pinned evidence and coverage denominator.
- `docs/TRUST_BOUNDARY.md`: exact trusted computing base and non-claims.
- `docs/DISCREPANCIES.md`: upstream/document/implementation disagreements.
- `fixtures/e1/`: real capture, independently constructed request, and attacks.
- `mm1/` and `spec/`: reviewed embedding and proof-generation templates.
- `src/`, `tests/`, and `scripts/`: reproducible capture/proof/verification and
  adversarial CI.

The next design review should occur after E1 and before generalizing the
signature, substitution, conversion, or cubical machinery.
