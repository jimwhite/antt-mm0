# Implementation learnings

This file records validated lessons from A0/A1. It is a guide to the traps that
actually occurred, not a list of hypothetical best practices. Items marked as
future work are not established results.

## 1. Producer acceptance is not independent verification

The real eight-item E1 export had a clean upstream trust report, and
`antt-core --kernel both` accepted the source. Those results are useful capture
and differential evidence only. Independent assurance came from a reproducible
MM1-generated `.mmb` checked by the parser-enabled MM0 C verifier against the
fixed base plus exact external request.

The `NO_PARSER` experiment is especially important: a changed target incorrectly
passed that build. Strict verification therefore always compares declarations
with the supplied specification and uses the parser-enabled C binary.

## 2. Upstream hashes do not bind an assertion

The export documentation explicitly leaves a definition's name, interface/body
pairing, admission, session ordering, and completeness outside its digests. Our
request therefore contains the complete export, root name/item number, and exact
expected interface/body messages. Rust checks every message SHA-256 and performs
a byte-exact re-encoding, but MM0 does not treat the digest as an identity.

Adversarial tests recompute valid producer hashes after changing a binder, type,
dependency, admission, or root name. Those packages must still fail semantically.
A stale-digest test alone would not exercise the important attack.

## 3. Read the actual wire grammar, not a plausible approximation

The first synthetic MM1 prototype made five concrete format mistakes:

- Header and message tags are length-prefixed `str`, not raw magic bytes.
- `Type 0` contains tag 5, a zero U64 constant, and a zero U32 summand count.
- A body message has no level-arity field; the interface does have one.
- Definition fields interleave digest/interface and digest/body messages.
- The real capture has seven built-in definitions before `id`; a zero-prelude
  synthetic file did not exercise the production layout.

The request grammar also uses U8 profile/policy fields, not U32. These were fixed
before claiming a real-capture result. The real interface is 52 bytes and the
body 29 bytes. `spec/REQUEST.md` is now the canonical contract.

## 4. Raw and annotated terms are different layers

The E1 raw type is `Pi(Type 0, Pi(Var 0, Var 1))`; its body is
`Lam(Lam(Var 0))`. The annotated derivation supplies domain/codomain and level
information, then `Erase` relates it to those exact raw terms. Erasure is not an
license to equate arbitrary annotated terms.

Rule naming matters: J2 is the framework product, while the ordinary type-level
identity uses P1 and R1 classification. T5 concerns levels, C9 proposition
symbols, and HV/HU V/composite computation. They were incorrectly tempting as
identity dependencies but do not belong to monomorphic E1.

One early prototype also allowed every annotated universe to erase to raw Type 0.
That was unsound for the chosen raw encoding and was restricted to `atype l0`.
Generalizing levels in A2 requires new review, not reusing that shortcut.

## 5. DAG and parser checks need explicit bounds

The Rust reader uses iterative parsing, length/count limits, exact EOF, UTF-8
checks, item-number/order checks, completed-node-only back-references, and
unknown-tag rejection. It successfully parsed and re-encoded all 9,646 bytes and
16 items of the complete upstream golden session.

A completed shared node is valid; an ordinal naming an incomplete ancestor is
not. The formal E1 MM0 profile is deliberately smaller and accepts only the
identity's flat Var/Type-0/Pi/Lam streams. Rust's additional DAG validation is a
capture diagnostic, not proof of general MM0 DAG support.

## 6. String representations are not automatically equal

A structured `sadd` string and a flat right-nested `scons` string can have the
same byte list under `s2n` without being definitionally equal in MM0. The first
proof architecture relied on an equality the public statement did not contain.

The working architecture consumes exact flat bytes directly:

- `TakeN` strips one character at a time;
- `StrLen` measures literal prefixes;
- `Exact` combines those relations for fixed magic;
- `BytesField` and `StrField` parse length-prefixed data.

No append-associativity or host serialization equality is needed. The fixed base,
public request, and concrete proof all use the same flat representation.

## 7. MM1 numeric normalization needs controlled forms

The real 5,359-byte capture exposed several producer-side issues:

- Naively converting a unary 5,359 length with `norm_num` overflowed its stack.
- Nested calls need explicit `{,norm_num : $ left = right $}` goals rather than
  relying on inference through unresolved metavariables.
- Only `dec0` through `dec9` were available for the small-number shortcut.
- The hexadecimal zero `x0` and Peano zero `0` do not unify in a `TakeN_0` tail.
- Byte arithmetic needs `(ch …)` parentheses so `ch` is not applied to the tail.
- A multi-digit hexadecimal base under `suc` needs parentheses too.
- `digest_size = 32` is definitionally unary in the base, so digest proofs retain
  unary `TakeN_S` chains instead of adding a mismatched cast.

The production generator now normalizes indices in at most 64-successor chunks
and uses the generic `TakeN_cast` equality-substitution rule. This fixed proof
production without increasing verifier limits or adding a trusted fast path.
The resulting MMB is about 2.16 MB; independent C verification is fast on E1,
but no general scalability conclusion follows.

## 8. Fixed declarations and concrete evidence must stay separate

The fixed base has 45 generic schema/typing axioms and no request-specific names.
Concrete byte strings and helper proofs are local in the generated MM1 file. The
public MM0 specification contains only the flattened reviewed base and the
`request_valid` theorem for the exact request bytes.

`verify` does not run MM1 or trust generated declarations. It compares
`proof.mm0` byte-for-byte with its independently reconstructed specification,
then invokes MM0 C. An appended axiom therefore fails before the C verifier.
A separately mutated public raw body also fails directly in the C verifier.

An initial production-generation error placed helper declarations after the
public theorem's `=`. The generator now emits a complete MM1 file with helpers
first and `pub theorem request_valid` last.

## 9. Reproducibility includes provenance and lifecycle

Two local release attempts of `antt-elab` were OOM-killed on a 7.5 GiB host. A
one-job debug build succeeded in about 19 minutes and generated the checked E1
capture. This was recorded, not described as release success.

Debug and release producers emit different build strings. CI builds release
AnTT and proves a fresh release capture rather than comparing unlike export
bytes or normalizing their provenance. Heavy jobs should use the v8/32 GB
profile, but job count remains one until measurements justify more.

Proof output is created in a temporary directory and renamed only after
independent verification. Existing destinations are refused up front. This
prevents a failed producer from leaving a stale proof that appears successful.

## 10. CI failures are not proof failures

The first approved self-hosted run failed during `actions/checkout` because it
could not fetch the run SHA; no repository build step ran. The workflow now uses
the selected `github.head_ref || github.ref` with `actions/checkout@v7.0.1`.
`runner.temp` was also invalid in job-level `env`, so isolated upstream clones
live in `.ci/` under `github.workspace`. A later macOS step failed in `xcrun`
with `errno=Argument list too long` during linking. The short Cargo target path
did not remove that host linker error. CI now runs all steps in a pinned Linux
Docker image, avoiding the macOS linker from the critical path. GitHub then
rejected job-level `container:` because container jobs require Linux runners,
so the macOS workflow uses an explicit `docker run` and one complete
`scripts/ci-linux.sh` gate. The first explicit pull also hit a locked macOS
keychain through Docker's credential helper. An empty `auths` map was not enough:
Docker Desktop could still auto-select a helper. CI now disables helpers and uses
an empty public Docker Hub auth entry in isolated `DOCKER_CONFIG`, rather than
requesting an interactive unlock or storing real credentials. Scripts still honor `CARGO_TARGET_DIR`; this is build
infrastructure, not a change to the trusted verification path. Local Docker checks also need an isolated target
directory: reusing host-built binaries across different glibc versions produced
loader errors until the container built in its own target path. The official
image's active toolchain can be named `1.100.1` rather than `stable`, so installing
clippy with `--toolchain stable` left the active toolchain without it. CI installs
clippy and rustfmt for the active toolchain instead. A shared
`CARGO_TARGET_DIR` also redirects upstream AnTT binaries, so `ANTT_EXPORT` and
`ANTT_CORE` must be derived from that absolute target path rather than the
upstream default `antt/target` directory. The same rule applies to the attack
script's own `antt-mm0` binary: every helper, not just the producer build, must
honor `CARGO_TARGET_DIR`.

A queued, waiting-for-approval, checkout-failing, or build-failing workflow is
not a green validation. Conversely, these infrastructure outcomes say nothing
about the validity of the already locally checked E1 proof. Record each layer
separately.

The upstream proved kernel is Linux-only. The successful both-kernel differential
was therefore run on Linux; macOS CI uses `new` and records that it is new-only.
This is not a silent reduction in claimed MM0 assurance, which never depended on
either upstream kernel. A future Linux release runner can repeat both remotely.

## 11. The remaining hard problems are not solved by E1

E1 checks one selected item, not its prelude derivations. It does not prove a
general `valid_derivation -> derivable` reflection theorem, signature/environment
extension, conversion completeness, semantic consistency, or correctness of the
Rust/C executables. SHA-256 is not computed in MM0 in this profile.

A2 must address dependent application, capture-avoiding substitution,
weakening, universe expressions/constraints, and explicit conversion witnesses.
Later cubical work needs face-sensitive contexts and computation, not endpoint
sampling. Native arithmetic must be proof-producing rather than trusted host
arithmetic. Rattle MIR and ELF labels additionally require exact claim and byte
bindings; a checked evaluator theorem is not automatically a theorem about a
compiled checker binary.

These boundaries are intentional. They let the project obtain useful evidence
without turning a narrow successful demonstration into an unjustified general
claim.
