# Developer and operator how-to

This guide gives reproducible commands for the current E1 implementation and a
concrete path into A2. Read `AGENTS.md` for invariants and `docs/PLAN.md` for the
long-term roadmap. All commands run from the repository root unless stated.

## 1. Environment and pinned inputs

The exact upstream commits and specification blob IDs are in `upstream.lock`.
Use separate checkouts; do not edit them.

| Variable | Purpose |
|---|---|
| `RATTLE_ROOT` | Rattle checkout at `3237c1496bb7566637d2bacf51c67d8c984d4e56` |
| `MM0_ROOT` | MM0 checkout at `d2ba6e7d019bdd6134dd89b477becb7fc6e71e43` |
| `MM0_C` | Parser-enabled MM0 C verifier executable |
| `MM0_RS` | Pinned MM1 compiler executable, needed for generation only |
| `ANTT_EXPORT` | Upstream `antt-export` producer |
| `ANTT_CORE` | Upstream both-kernel differential oracle |
| `CARGO_TARGET_DIR` | Optional target override; proof scripts honor it, including short CI paths |

```sh
export RATTLE_ROOT=/path/to/rattle
export MM0_ROOT=/path/to/mm0
scripts/check-upstream-lock.sh
```

For VS Code development, **Dev Containers: Reopen in Container** uses the pinned
Linux image and installs both Rust toolchains. Its first-time setup runs the MM0
bootstrap and smoke tests below and exports the MM0 paths automatically. Rattle
remains a separate, unmodified checkout; set `RATTLE_ROOT` before producer work.

Expected successful output ends with `upstream commit and document blob locks
verified`. A pin mismatch is a review event, not something to bypass.

## 2. Verify the checked E1 bundle (fastest path)

Only the Rust CLI and parser-enabled C verifier are needed. Rattle, AnTT, Lean,
MM0 source, network access, and the MM1 compiler are not verification
requirements.

```sh
cargo build --locked
MM0_C=/path/to/mm0-c cargo run --locked -- verify \
  --request fixtures/e1/request.bin --proof fixtures/e1/proof
```

For the same process separation used by the reproduction script:

```sh
env -i PATH=/usr/local/bin:/usr/bin:/bin MM0_C=/path/to/mm0-c \
  "$PWD/target/debug/antt-mm0" verify \
  --request "$PWD/fixtures/e1/request.bin" --proof "$PWD/fixtures/e1/proof"
```

Success begins `VERIFIED DERIVATION profile=e1 root=id item=7`. It covers only
the selected identity item. It does not check all prelude derivations.

Inspect the claim, assumptions, and profile without treating inspection as
verification:

```sh
cargo run --locked -- inspect --proof fixtures/e1/proof \
  --show-assumptions --show-rule-coverage
```

## 3. Build and smoke-test the MM0 toolchain

```sh
scripts/bootstrap-mm0.sh
# The script prints MM0_ROOT, MM0_C, and MM0_RS values. Export those paths, e.g.:
export MM0_ROOT="$PWD/build/mm0/src"
export MM0_C="$PWD/build/mm0/bin/mm0-c"
export MM0_RS="$PWD/build/mm0/bin/mm0-rs"
scripts/validate-mm0.sh
```

The bootstrap explicitly checks out the locked MM0 commit, compiles `main.c`
without `NO_PARSER`, and builds `mm0-rs --locked`. The smoke test accepts a
known-good tutorial proof, rejects an invalid proof opcode, and rejects a
changed public target. If a changed target passes, stop: parser comparison is
not protecting the claim.

The C verifier's defaults are compile-time limits. Do not raise them to hide a
proof-generation problem; chunk or restructure evidence and record the resource
issue.

## 4. Run Rust tests and lint

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python3 scripts/check-docs.py
```

The documentation gate checks required guidance, local Markdown links, trust
invariants in `AGENTS.md`, and complete phase 0–11 coverage.

The suite includes SHA-256 vectors, request round trips, term/back-reference
tests, the complete upstream golden export, real-capture adversarial repacks,
proof-generation structure, and stale-output lifecycle checks. A test compile
without running the tests is not sufficient evidence.

For a release CLI:

```sh
cargo build --release --locked
env -i PATH=/usr/local/bin:/usr/bin:/bin MM0_C="$MM0_C" \
  "$PWD/target/release/antt-mm0" verify \
  --request "$PWD/fixtures/e1/request.bin" --proof "$PWD/fixtures/e1/proof"
```

## 5. Reproduce capture and differential evidence

Build the three upstream tools from the pinned AnTT nightly. Release is the
preferred full-resource path:

```sh
cd "$RATTLE_ROOT/antt"
CARGO_BUILD_JOBS=1 cargo +nightly-2026-08-15 build --release --locked \
  -p antt -p antt-core -p antt-export
cd - >/dev/null
export ANTT_EXPORT="$RATTLE_ROOT/antt/target/release/antt-export"
export ANTT_CORE="$RATTLE_ROOT/antt/target/release/antt-core"
```

If `CARGO_TARGET_DIR` is overridden, producer binaries are instead under
`$CARGO_TARGET_DIR/release/` (or `debug/` for the low-memory profile). Set
`ANTT_EXPORT` and `ANTT_CORE` to that same absolute target path; do not leave them
pointing at `RATTLE_ROOT/antt/target`.

On a low-memory host, use the debug profile and corresponding binary paths:

```sh
cd "$RATTLE_ROOT/antt"
CARGO_BUILD_JOBS=1 cargo +nightly-2026-08-15 build --locked \
  -p antt -p antt-core -p antt-export
cd - >/dev/null
export ANTT_EXPORT="$RATTLE_ROOT/antt/target/debug/antt-export"
export ANTT_CORE="$RATTLE_ROOT/antt/target/debug/antt-core"
```

Then:

```sh
scripts/capture-e1.sh
scripts/diff-e1.sh
# Linux runs both kernels. macOS records new-only because proved is Linux-only.
# On Linux you can explicitly request one kernel:
DIFF_REFERENCE=new scripts/diff-e1.sh
```

Capture parses the container, checks producer message digests, and re-encodes
it byte-for-byte. The request helper selects root `id`, item 7, and writes the
exact request. It is a caller convenience, not an independently chosen contract;
review it before using it.

By default a fresh capture must match the checked debug fixture. For a different
producer profile, set `MATCH_FIXTURES=0` and use the generated paths under
`build/e1-capture/`. Never compare release and debug bytes after removing their
build strings.

To intentionally replace the checked debug capture:

```sh
UPDATE_FIXTURES=1 scripts/capture-e1.sh
```

Review source, provenance, sizes, hashes, and all semantic attacks afterward.

## 6. Regenerate and independently verify the E1 proof

```sh
scripts/prove-e1.sh
```

The script builds the CLI, generates a fresh proof, runs independent MM0
verification, verifies again with a scrubbed environment, and compares the
`.mm0`, `.mmb`, and request with `fixtures/e1/proof/`.

For a fresh release capture instead:

```sh
PACKAGE="$PWD/build/e1-capture/package" \
REQUEST="$PWD/build/e1-capture/request.bin" \
OUT="$PWD/build/e1-release-proof" \
MATCH_FIXTURES=0 scripts/prove-e1.sh
```

To intentionally replace the checked bundle:

```sh
UPDATE_FIXTURES=1 scripts/prove-e1.sh
# Then prove that it is deterministic:
scripts/prove-e1.sh
```

Do not hand-edit `proof.mm0` or `proof.mmb`. `proof.mm1` and the copied Peano
sources are retained for reproduction; `verify` does not execute them.

## 7. Run proof and specification attacks

```sh
PACKAGE="$PWD/fixtures/e1/package" \
REQUEST="$PWD/fixtures/e1/request.bin" \
PROOF="$PWD/fixtures/e1/proof" \
scripts/test-proof-attacks.sh
```

The script requires rejection of an appended axiom, a changed public raw body
(direct C-verifier rejection), a truncated MMB, a wrong root, and stale output
reuse. `cargo test --test e1_attacks` separately checks malformed
back-references, bad binders, wrong types, missing dependencies, forged
admission, and a renamed/rehashed repack.

Exit statuses: 0 exact success; 2 malformed; 3 invalid proof/claim/spec; 4
unsupported/policy; 5 missing dependency/tool; 6 resource exhausted; 7 internal
or unexpected I/O. A status of 6 is not evidence of invalidity.

## 8. Reproduce or update the fixed theory and rule inventory

Verify without changing files:

```sh
scripts/validate-e1-base.sh
```

This reconstructs the flattened base, compares it byte-for-byte, compiles the
generic MM1 declarations, verifies them, and rejects request-specific names in
the fixed base.

After intentionally editing both `spec/e1-base-source.mm0` and
`mm1/e1-base.mm1`:

```sh
scripts/update-e1-base.sh
scripts/prove-e1.sh
scripts/test-proof-attacks.sh
```

Review the new generic axioms and statements carefully. A generic rule added to
the base changes the trusted encoding; it is not merely a code-generation
change. Do not add package-specific escape hatches.

Regenerate the 278-rule inventory from the pinned theory index:

```sh
scripts/inventory-rules.py --rattle "$RATTLE_ROOT" \
  --output spec/rules.csv --implemented
```

Run without `--implemented` while E1 is still being validated. The default marks
selected E1 entries `in-progress`; `--implemented` is appropriate only after the
real positive and negative MM0 checks pass. The generator writes LF line endings
so `git diff --check` remains clean.

## 9. Debug an MM1 failure efficiently

1. Keep the generated MM1 as untrusted diagnostics, but do not weaken the MM0
   target or add an axiom.
2. Reduce the failing equation/relation to a small standalone `.mm1` importing
   `e1-base.mm1` and the pinned Peano files.
3. Test numeric equations separately from relation unification. Use explicit
   `{,norm_num : $ left = right $}` goals.
4. Check syntactic forms: `(ch …)` in arithmetic, parentheses around multi-digit
   hexadecimal bases under `suc`, `0` versus `x0`, and only `dec0`–`dec9` for the
   small shortcut.
5. Check representation: use flat byte strings, not a differently associated
   `sadd` representation of the same bytes.
6. For large indices, use the existing chunk/cast mechanism rather than raising
   stack limits. Record resource failures as inconclusive producer failures.
7. Once the minimal example passes, fix the generator and rerun deterministic
   production proof generation plus the complete attack suite.

Useful references are `src/mm1.rs`, `spec/e1-base-source.mm0`,
`mm1/e1-base.mm1`, and `docs/LEARNINGS.md` sections 6–8.

## 10. Suggested next steps: A2 in small reviewable slices

Work in this order and stop for review if the encoding must change globally:

1. **Write E2 judgments first.** Add dependent application, the fully annotated
   `app` form, and the exact raw/annotated expected-type relation. Include the
   upstream P1.e/R1 citations and keep E1 artifacts unchanged.
2. **Prove scoped operations.** Implement and prove shift, substitution, and
   weakening over the annotated syntax before using beta reduction. Add tests
   with an extra binder and a dependent result so a bad shift is observable.
3. **Add explicit conversion.** Start with beta and permitted delta/equality
   witnesses and a typing-by-conversion rule. Do not introduce unbounded proof
   search or claim completeness/termination without a separate proof.
4. **Add universe expressions.** Model the actual canonical level normal form,
   instantiation, joins, offsets, and constraint certificates. Test at least two
   valuations; do not copy Lean's level rules.
5. **Create the E2 request/profile version.** Reuse the exact-byte request
   design, but version new judgments rather than silently changing E1. Generate
   the upstream universe-polymorphic identity specialized at a concrete level
   and a dependent application fixture.
6. **Run paired evidence.** For each positive E2 case, produce explicit base and
   any accelerated certificate for the same claim/assumptions. Reject wrong
   levels, bad argument types, invalid shifts, stale annotations, and
   universe-in-type-instantiation errors.
7. **Update the gate and docs.** Record exact artifact sizes/timings, coverage,
   discrepancies, TCB changes, and remaining limits. Only then consider E3
   cubical syntax; do not begin a broad cubical normalizer first.

The next implementation should be a narrow, independently checked dependent
application/substitution slice, not a rewrite of the current verified E1 path.

## 11. CI operations

For a local Linux-container smoke test, use an isolated target directory rather
than the host's `target/` (their glibc/toolchain artifacts may be incompatible):

```sh
docker run --rm -e CARGO_TARGET_DIR=/tmp/antt-mm0-docker-target \
  -v "$PWD:/work" -w /work \
  rust:1.100-bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d \
  bash -c 'rustup component add clippy && cargo test --locked && \
    cargo clippy --locked --all-targets -- -D warnings && \
    python3 scripts/check-docs.py'
```

For the complete release gate in the same Linux image used by CI:

```sh
docker run --rm --init -e CARGO_BUILD_JOBS=1 \
  -v "$PWD:/work" -w /work \
  rust:1.100-bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d \
  bash /work/scripts/ci-linux.sh
```

Push normally to run the self-hosted release workflow, then inspect:

```sh
gh run list --limit 3
gh run watch RUN_ID --exit-status
# If it fails:
gh run view RUN_ID --log-failed
```

The workflow uses the selected branch/PR ref and `actions/checkout@v7.0.1`.
It then runs `scripts/ci-linux.sh` through an explicit `docker run` in the
pinned image from `upstream.lock`. Job-level `container:` is unsupported on the
macOS runner; the runner must provide Docker, but its service need not be
containerized. The workflow uses an isolated `DOCKER_CONFIG` with credential
helpers disabled and an empty public Docker Hub auth entry, because Docker
Desktop can otherwise auto-select a keychain helper even for public images. Isolated upstream clones live in ignored `.ci/`; `runner.temp`
must not be used in job-level `env`. CI uses the short `/tmp/antt-mm0-target` Cargo directory to
avoid macOS linker argument/path limits; `prove-e1.sh` honors `CARGO_TARGET_DIR`.
The v8/32 GB profile is preferred for heavy builds, while `CARGO_BUILD_JOBS=1`
remains the conservative default.

A maintainer approval, queued job, successful checkout, or completed build stage
is not final validation. Report the exact final run conclusion and distinguish
infrastructure failure from a proof/specification rejection.
