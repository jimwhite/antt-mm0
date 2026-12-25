# antt-mm0

Independent Metamath Zero (MM0) checking for evidence produced by Rattle's AnTT.
The upstream elaborator, kernels, caches, hashes, and verdicts are **untrusted
producers**, not the root of trust.

## Status

- **A0:** locked upstreams and rule inventory; parser-enabled MM0 positive and
  negative smoke tests; byte-exact parsing of the complete upstream golden
  export.
- **A1:** complete for the selected monomorphic identity item. The real capture,
  fixed-theory reproduction, independent MM0 proof, fresh proof reproduction,
  scrubbed-environment verification, and all adversarial tests pass. This earns
  only **DERIVATION (E1 profile)** for that item, not the whole export.
- **Not claimed:** full dependent/universe rules, cubical reasoning, semantic
  consistency, native extensions, Rattle MIR/ELF, verified checker binaries, or
  browser deployment.

Start with [future-worker guidance](AGENTS.md). See the
[complete project plan](docs/PLAN.md), [trust boundary](docs/TRUST_BOUNDARY.md),
[baseline evidence](docs/BASELINE.md), [implementation learnings](docs/LEARNINGS.md),
[developer/operator how-to](docs/HOWTO.md), [request/byte grammar](spec/REQUEST.md),
and [discrepancy log](docs/DISCREPANCIES.md).

## Design

A request contains the exact whole export, root name/item number, and expected
interface/body messages. `prove` is an untrusted MM1 evidence generator.
`verify` reconstructs the specification from an embedded fixed theory plus the
caller's exact request bytes, rejects every other declaration or claim change,
and invokes the independently built MM0 C verifier with specification parsing
enabled. Rust's parser and SHA-256 checks provide bounded schema validation and
producer-consistency diagnostics; they are not a second trusted kernel.

The narrow E1 judgment is:

```text
id : Pi(Type 0, Pi(Var 0, Var 1))
id = Lam(Lam(Var 0))
```

The MM0 embedding uses de Bruijn indices, separate raw and annotated syntax,
erasure, context weakening, and only the required T4/P1/J9/R1 rules. Peano and
`peano_hex` foundation/encoding axioms are reported separately from assumptions
used by the selected AnTT theorem.

## Build and test

CI uses the repository's self-hosted runner with an explicit `docker run` in a
pinned Linux image for release-mode upstream builds and fresh-capture proof
checking. Local low-memory
captures can use the debug profile
below; their different producer build strings are preserved, not normalized.

The Rust CLI has no third-party crate dependencies:

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

### VS Code devcontainer

With the Dev Containers extension installed, run **Dev Containers: Reopen in
Container** from the repository folder. The devcontainer uses the pinned Linux
image from `upstream.lock` and provides Rust 1.100, the AnTT nightly toolchain,
GCC, Git, Python, and rust-analyzer. First-time setup builds the locked MM0
checkout in the ignored `build/mm0/` directory, runs its positive and negative
smoke tests, and configures `MM0_ROOT`, `MM0_C`, and `MM0_RS`.

Cargo's registry and target directory use per-container volumes. The Rattle
checkout and producer binaries are not prebuilt; follow the producer steps below
when fresh captures or differential checks are needed.

Build the pinned MM0 tools and validate the trusted seed:

```sh
scripts/bootstrap-mm0.sh
scripts/validate-mm0.sh
```

Set `RATTLE_ROOT` to a checkout at the commit in `upstream.lock`, then build the
producer tools. A one-job debug build is the low-memory option:

```sh
cd "$RATTLE_ROOT/antt"
CARGO_BUILD_JOBS=1 cargo +nightly-2026-08-15 build --locked \
  -p antt -p antt-core -p antt-export
```

## Reproduce E1

The checked-in bundle can be verified without running any producer or MM1
compiler:

```sh
MM0_C=/path/to/mm0-c cargo run --locked -- verify \
  --request fixtures/e1/request.bin --proof fixtures/e1/proof
```

To regenerate the capture and proof from source:

```sh
export RATTLE_ROOT=/path/to/rattle
export MM0_ROOT=/path/to/mm0
export MM0_C=/path/to/mm0-c
export MM0_RS=/path/to/mm0-rs
export ANTT_EXPORT="$RATTLE_ROOT/antt/target/debug/antt-export"
export ANTT_CORE="$RATTLE_ROOT/antt/target/debug/antt-core"

scripts/capture-e1.sh                 # fresh capture must match checked bytes
scripts/diff-e1.sh                    # upstream both-kernel oracle only

cargo run --locked -- prove \
  --package fixtures/e1/package --request fixtures/e1/request.bin \
  --profile e1 -o build/e1-proof
cargo run --locked -- verify \
  --request fixtures/e1/request.bin --proof build/e1-proof
cargo run --locked -- inspect --proof build/e1-proof \
  --show-assumptions --show-rule-coverage
```

Verification does not run `antt`, `antt-core`, Rattle, Lean, or the MM1 compiler.
It needs the external request, proof bundle, fixed embedded specification, and
parser-enabled `MM0_C`. Output directories are never reused after failure.

To recapture intentionally, run `UPDATE_FIXTURES=1 scripts/capture-e1.sh` and
review the changed export and request. `request` is an explicit caller
convenience, not independent evidence of the desired contract.

## Exit statuses

| Status | Meaning |
|---:|---|
| 0 | The exact requested claim and policy verified successfully |
| 2 | Malformed input or command line |
| 3 | Invalid proof, claim mismatch, or specification injection |
| 4 | Unsupported rule, declaration, or policy |
| 5 | Missing dependency/tool |
| 6 | Bounded resource exhausted; inconclusive, not invalidity |
| 7 | Internal or unexpected I/O error |

## Layout

- `spec/`: rule coverage and flattened reviewed MM0 foundation
- `mm1/`: proof-producing E1 theory
- `src/`: bounded export/request handling and proof orchestration
- `fixtures/`: pinned upstream vectors, real E1 capture, and adversarial tests
- `scripts/`: reproducible locks, capture, differential, and verification
- `docs/`: plan, TCB, discrepancies, and measured baseline

Upstream golden vectors retain their Apache-2.0 license under
`fixtures/upstream/`. The Peano sources retained for proof reproduction under
`fixtures/e1/proof/` come from the pinned MM0 checkout and are CC0; their license
is included as `LICENSE.txt`. The repository's own implementation remains under
the root GPL-3.0 license.
