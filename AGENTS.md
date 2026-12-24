# Guidance for future workers

This repository checks AnTT evidence with Metamath Zero (MM0). Correctness means
more than making a tool print `accepted`: the exact requested bytes, statement,
theory, admission policy, and proof must agree. Read this file before changing
code or generated proof artifacts.

## Start here

1. Run `git status --short --branch`; do not overwrite another worker's changes.
2. Read `upstream.lock`, `docs/TRUST_BOUNDARY.md`, `docs/PLAN.md`, and the
   relevant part of `docs/HOWTO.md`.
3. Read `docs/LEARNINGS.md` before touching export parsing, MM0/MM1, or CI.
4. Run `cargo test --locked` and, if `MM0_C` is configured, verify the checked
   E1 bundle before changing it.
5. Keep upstream checkouts pristine. Pin and inspect changes rather than editing
   Rattle or MM0 to make a fixture fit.

Current status: A0 and the narrow A1 monomorphic identity demonstration are
implemented and locally verified. A2 is the next milestone. Cubical rules,
records/data/HITs, sealing, native extensions, full AnTT-library closure, Rattle
MIR/ELF, semantic consistency, and verified checker binaries are not implemented.

## Non-negotiable trust rules

- **Never use `NO_PARSER`.** The MM0 C verifier must compare public declarations
  with the reviewed specification. Test both a good proof and a mutated target.
- **The fixed theory is reviewed input; the request is external input.** A proof
  generator may emit only local evidence and the final theorem for that request.
  It may not add an axiom, change a rule, or change the public claim.
- **Do not add an axiom to make a package pass.** Generic schema/typing axioms in
  the reviewed base are part of the embedding TCB. Peano/`peano_hex` foundation
  axioms and assumptions used by an AnTT theorem are reported separately.
- **Hashes are not identity.** Exact request/export/message bytes are the
  initial binding. Producer SHA-256 checks are consistency diagnostics only;
  they do not authenticate names, admissions, body pairing, or closure.
- **Rust capture and MM1 generation are untrusted.** They may improve rejection
  and diagnostics, but successful assurance requires parser-enabled MM0.
- **Differential agreement is testing, not soundness.** `antt-core --kernel both`
  is an oracle available on Linux. The proved kernel is Linux-only, so macOS CI
  runs `new` and reports that limitation; never claim both ran there. Neither
  oracle upgrades an assurance label.
- **No silent profile widening.** Unsupported tags, declarations, dependencies,
  admission modes, universe rules, or policies are non-success.
- **Resource exhaustion is inconclusive.** A timeout, OOM, stack overflow, or
  limit is not a logical invalidity result.
- **Preserve negative controls.** A semantic repack with recomputed hashes must
  still fail at the proper layer. Never delete or weaken an attack to get green.

The checked E1 label covers only the selected closed `id` item. The seven
prelude records are parsed but not derivation-checked. E1 has no general
`derivable`/base-check reflection theorem, full DAG decoder in MM0, MM0 SHA-256
implementation, or general environment-extension theorem. Do not imply otherwise.

## Architecture to preserve

```text
AnTT bytes -> bounded capture + caller request
           -> untrusted MM1 evidence generation
           -> fixed flattened MM0 base + exact request theorem
           -> byte-identical specification comparison
           -> parser-enabled independent MM0 C verification
```

Raw and annotated AnTT syntax remain distinct. Variables use de Bruijn indices;
MM0 binders are not AnTT binders. Direct byte consumption (`TakeN`, `StrLen`) is
intentional: structured `sadd` terms are not definitionally equal to flat byte
strings. Large indices use bounded numeric chunks and `TakeN_cast`; do not replace
this with unbounded unary `norm_num` calls.

## Repository map

- `upstream.lock`: exact commits, toolchain, theory/export blob IDs.
- `spec/rules.csv`: generated 278-rule denominator and implementation status.
- `spec/REQUEST.md`: authoritative request and E1 wire grammar.
- `spec/e1-base-source.mm0`: unflattened reviewed E1 declarations.
- `spec/e1-base.mm0`: generated flattened base embedded by the verifier.
- `mm1/e1-base.mm1`: generic MM1 declarations corresponding to the MM0 source.
- `src/export.rs`: bounded export reader, DAG checks, canonical re-encoding.
- `src/request.rs`: binary request codec and exact selected-item binding.
- `src/mm1.rs`: production proof/evidence generator.
- `src/proof.rs`: proof orchestration and independent verification.
- `fixtures/e1/`: real debug capture, exact request, checked proof, provenance.
- `fixtures/upstream/`: unmodified Apache-licensed upstream vectors and license.
- `scripts/`: reproducible lock, build, capture, proof, and attack workflows.
- `docs/`: full roadmap, TCB, baseline, learnings, how-to, discrepancies.

Do not fork or copy upstream projects into this repository unnecessarily. Keep
upstream license/provenance files with vendored vectors. Generated MMB and
flattened specifications are checked artifacts, not hand-editing targets.

## Routine validation

Use the smallest relevant gate, then run the full milestone gate before release.
The Rust CLI intentionally has no third-party crate dependencies.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python3 scripts/check-docs.py
```

With `MM0_C` pointing to a parser-enabled verifier:

```sh
cargo run --locked -- verify \
  --request fixtures/e1/request.bin --proof fixtures/e1/proof
```

For capture/proof/theory changes, also run the applicable scripts:

```sh
scripts/check-upstream-lock.sh       # RATTLE_ROOT and MM0_ROOT required
scripts/validate-mm0.sh              # good, corrupt-MMB, mutated-target controls
scripts/validate-e1-base.sh          # fixed base reproduction and verification
scripts/capture-e1.sh                # fresh capture must match unless overridden
scripts/diff-e1.sh                   # differential oracle only
scripts/prove-e1.sh                  # regenerate, verify, compare, env-scrub verify
scripts/test-proof-attacks.sh        # proof/spec/root/truncation/stale-output attacks
```

`prove-e1.sh` requires `MM0_ROOT`, `MM0_C`, and `MM0_RS`; capture/diff also need
`RATTLE_ROOT`, `ANTT_EXPORT`, and `ANTT_CORE` as described in `docs/HOWTO.md`.
Do not claim a script passed if it was unavailable, skipped, or only compiled.

### Change-to-gate matrix

| Change | Minimum validation before claiming success |
|---|---|
| Documentation only | Review links, scope claims, commands, and `git diff --check` |
| Rust parser/request/CLI | fmt, clippy, all Rust tests, real capture, relevant attacks |
| Fixed MM0/MM1 base | `validate-e1-base.sh`, regenerate proof, full attack gate |
| MM1 generator | generation test, deterministic fresh proof, scrubbed verify, attacks |
| Capture fixture | fresh capture, provenance/hash review, all semantic attacks |
| Request schema | version the format, update `spec/REQUEST.md`, MM0 parser, request codec, fixtures, and mismatch tests together |
| Upstream pin | review diffs, update every blob lock, regenerate inventory/fixtures, record discrepancies, full gate |
| New rule/profile | specification citation, sound derivation, positive/negative tests, coverage update, independent proof |

## Editing generated artifacts safely

- Change `spec/e1-base-source.mm0` and `mm1/e1-base.mm1` together. Use
  `scripts/update-e1-base.sh` to join, compile, verify, and install the flattened
  base; then regenerate and independently verify E1.
- Change `spec/rules.csv` only through `scripts/inventory-rules.py`. Use
  `--implemented` only after the actual positive and negative proofs pass.
- Use `UPDATE_FIXTURES=1 scripts/capture-e1.sh` or `scripts/prove-e1.sh` only for
  intentional artifact updates. Review every byte-level and provenance change.
- Do not normalize debug and release exports. The producer's build string is
  part of the exact capture; each gets its own request and proof.
- Never hand-edit `proof.mm0` or `proof.mmb` to repair a failed proof. Fix the
  theory or untrusted generator and regenerate. Mutation is for negative tests.

## Adding the next rule or profile (A2 workflow)

1. Cite the exact pinned theory rule and raw lowering rule. J2 is the framework
   product; ordinary type-level identity uses P1 with R1 classification.
2. Specify raw syntax, annotated syntax, erasure, contexts, levels, and judgment
   before writing proof-generation code. Add only the rules required by a small
   positive fixture.
3. Prove the required substitution/weakening/conversion facts in MM0. Do not
   infer soundness from a similarly named Rust function.
4. Keep E1 stable. Introduce an E2 profile/request version rather than silently
   changing what an existing E1 artifact means.
5. Add positive evidence and focused negatives: wrong level, bad de Bruijn shift,
   dependent result mismatch, invalid conversion, and stale annotation.
6. Compare an explicit base certificate with any accelerated path on the same
   claim. Keep a slow reference expansion for small cases.
7. Update coverage, trust/non-claims, discrepancy log, docs, and CI only after
   the exact independent MM0 proof passes.

Stop for design review before generalizing substitution, conversion, or cubical
machinery. Prefer a narrow correct E2 over a broad unproved kernel.

## CI, resources, and reproducibility

- CI checks out `github.head_ref || github.ref` with `actions/checkout@v7.0.1`,
  then invokes `scripts/ci-linux.sh` through an explicit `docker run` in the
  pinned image from `upstream.lock`. GitHub job-level `container:` is unsupported
  on the macOS runner. Keep the existing runner service; there is no need to run
  the Actions runner itself in Docker. CI uses an isolated `DOCKER_CONFIG` with
  no credential helper and an empty public Docker Hub auth entry; do not require
  an interactive macOS keychain unlock or store real registry credentials. A dedicated Linux runner is a separate future simplification.
- Use `.ci/` under the workspace for isolated CI clones; it is ignored. Do not
  use `runner.temp` in job-level `env`, where that context is unavailable.
- `CARGO_BUILD_JOBS=1` is intentional. CI also uses the short
  `/tmp/antt-mm0-target` directory to avoid macOS linker path/argument issues;
  scripts must honor `CARGO_TARGET_DIR`. The v8/32 GB sandbox profile is
  preferred for heavy builds, but increase parallelism only from measured data.
- The low-memory debug capture is a valid separate producer fixture. A local
  release OOM is not an upstream or proof rejection; record it accurately.
- Preserve exact commits and logs. Do not claim remote CI success from a local
  run, or local success from a queued/approved-but-unrun workflow.
- Output directories are never reused after producer failure. A stale bundle
  must never become evidence for a new request.

## Review and delivery

Make surgical changes, update directly related docs, and avoid unrelated fixes.
Run the complete milestone gate before marking a milestone done. Report actual
commands and outcomes, including unavailable/skipped checks. Keep commit history
clean, include the required Copilot co-author trailer, and do not commit secrets,
upstream build trees, `.ci/`, `build/`, or `target/`.

For detailed commands and troubleshooting, use `docs/HOWTO.md`. For rationale and
known traps, use `docs/LEARNINGS.md`. For long-term scope and acceptance gates,
use `docs/PLAN.md`.
