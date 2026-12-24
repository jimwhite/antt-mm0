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

## Objective and assurance model

The eventual deliverable is an independently reproducible MM0 proof of the exact
requested AnTT/Rattle proposition and its dependencies under a frozen theory and
explicit assumption policy, progressing from exported terms to exact MIR and
ELF binding. The root statement, byte binding, logical theory, reflective
soundness, and executable/runtime correspondence must remain separately
inspectable.

Four guarantees must never be conflated, and checker-binary correctness is a
fifth independent track:

| Label | What the checked evidence must establish |
|---|---|
| DERIVATION | A supplied term has the exact requested type in the pinned AnTT rules, with enumerated assumptions and exact export/request binding. |
| MIR | That type is the actual `IsVerified` claim for the exact linked Rattle MIR, main, limits, and quoted definitions. |
| REFINEMENT / EXECUTABLE | The checked backend/refinement theorem is instantiated for the exact executable bytes, entry/link configuration, target model, and hypotheses. |
| CHECKER-BINARY | The executable implementing a checker corresponds to the verified function under the named target semantics and actual invocation. |

A syntactic derivability result is not a semantic consistency proof. A theorem
about an evaluator is not automatically a theorem about its compiled binary.
An upstream `accepted`, a signed cache, a passing test execution, or a proof
about different bytes never earns one of these labels.

Beyond the small E1 request, packages must distinguish statement-only from
proof-body binding and carry original bytes or an independently verified binding,
canonical item identities and exact interfaces/bodies, ordered dependencies,
derivation witnesses, theory/profile IDs, proof artifacts, and root claims.
Producer verdicts, source hashes, timestamps, and benchmark results are audit
metadata, not certificates. Content IDs help caching but do not prove an
assertion. Strict comparison uses exact verified content; cryptographic hashes
enter the TCB only under separately reviewed assumptions.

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

## Complete program roadmap

The phases below preserve the original Milawa-style objective while sequencing
small reviewable evidence milestones. Feature profiles and checker-computation
levels are orthogonal: a new logical rule requires its own specification and
soundness evidence; a faster checker must imply acceptance by the preceding
level without adding logical power.

### Phase 0 -- Freeze upstreams and establish the trusted seed

**Delivered baseline.** `upstream.lock` pins Rattle/AnTT and MM0 commits,
toolchains, format/theory versions, and document blob IDs. The generated rule
inventory has a 278-rule denominator. Parser-enabled MM0 accepts a normal proof
and rejects a corrupt MMB and changed target. The complete upstream golden export
round-trips byte-for-byte. A dedicated real monomorphic identity capture and
both-kernel differential report are retained.

Continue preserving exact commands, clean-capture provenance, resource failures,
and discrepancies. No generated specification may introduce a package-specific
axiom. CI must reproduce these results from locked inputs.

### Phase 1 -- Bytes, raw syntax, and the initial derivation slice

**E1 delivered, not the whole phase.** The request binds exact export bytes,
root identity, interface/body messages, profile, and strict policy. Rust performs
bounded iterative container parsing, producer digest checks, completed-node DAG
validation, and byte-exact re-encoding. MM0 embeds raw/annotated terms, erasure,
contexts, and the identity-only T4/P1/J9/R1 derivation. The checked real artifact
and semantic attacks pass.

Still ahead: a general byte-to-tree relation, canonical full DAG support in MM0,
complete raw well-formedness for all term classes, general declaration dependency
ordering, valid environment prefixes, and explicit base-certificate relations.
Do not infer those from the identity-only proof.

### Phase 2 -- Dependent functions, substitution, universes, and conversion

Next milestone A2. Implement dependent application and fully annotated `app`,
capture-avoiding substitution, renaming/weakening/context extension, let and
annotation rules as needed, universe expressions/instantiation/joins/offsets,
and independently checked level-constraint certificates. Start with explicit
beta/permitted-delta conversion and typing-by-conversion; do not substitute
arbitrary proof search or propositional equality for judgmental equality.

Build small computational levels in order: C1 scoped operations, C2 one-step
reduction, C3 weak-head evaluation with sound results, C4 universe certificates.
Prove substitution and typing preservation and that accepted level/reduction
witnesses imply the upstream relations. Completeness and termination are
separate optional results until a decision procedure is claimed.

E2 gate: the upstream polymorphic identity specialized at a concrete level, an
identity application, and a dependent result that exposes substitution errors;
two level valuations and joins; negative wrong-level, bad-shift, bad-argument,
unsupported-universe, and stale-annotation attacks. Explicit base and accelerated
evidence must bind the same claim and assumptions.

### Phase 3 -- Cubical terms and face-sensitive computation

Implement the interval, substitutions, cofibrations and entailment, partial
systems, context restriction, overlaps, paths, coercion, homogeneous composition,
and specified V/universe operations in dependency order. Every derivation and
cache key carries its face/constraint context. Check raw shape even in impossible
branches, and compare overlapping reachable branches under the correct
restriction. Endpoint sampling is not a cubical checker.

Use conservative entailment/restriction certificates before considering a
complete normalizer. Prove substitution/restriction of judgments, system
coherence, path/partial boundaries, and actual computation rules. E3 includes
constant-family transport, path endpoints, a diagonal system, and a supported
universe operation; negatives mutate endpoints, overlaps, tubes, faces, and
out-of-scope dead-face branches. No added UIP, equality reflection beyond the
specified rules, or proof irrelevance.

### Phase 4 -- Signatures, data, generated eliminators, and sealing

Implement records, ordinary/indexed data, constructors, eliminators, strict
positivity, recursive constructor typing, higher-constructor boundaries, and the
formal signature calculus. Generate/check elimination and computation interfaces
instead of trusting producer claims. Surface pattern matching and tactics stay
outside the core checker.

Implement sealing/opening as specified, with symbol and extent/face behavior;
sealed bodies are checked and are not axioms. Prove signature extension,
positivity, generated interfaces, iota/projection computation, and permitted
unfolding. E4 covers pair projection, Nat/Vec elimination, circle/higher
boundaries, and sealed helper reuse, with negative recursion, index, boundary,
fabricated-equation, unauthorized-unfolding, and missing-body attacks.

### Phase 5 -- Native extensions, imports, and real AnTT libraries

Specify exact literal/primitive codecs and a reviewed extension registry. Native
natural/character/string computation must expand into justified ordinary
derivations or produce independently checked evidence; host arithmetic and
machine overflow are not trusted. Large-integer representation and
proof-producing arithmetic are performance work, not new logical authority.

Support standalone exports, whole dependencies, and then partial/import modes.
An admission flag is metadata. Imported declarations need a verified body or an
explicitly allowed assumption; named links resolve to exact previously verified
items. Compute the actual transitive closure through types, bodies, generated
signatures, and conversion. Report every axiom used, and prevent laundering via
aliases, sealed items, or wrappers.

E5 includes arithmetic beyond 2^64, strings/chars, and a real library theorem
with verified closure; unused classical axioms are separated from used ones.
Negative tests cover literal mutation/malformation, omitted native evidence,
dependency-body swap, missing bodies, and axiom laundering.

### Phase 6 -- Milawa-style reflective acceleration and scale

Consolidate proof-producing certified algorithms and level-soundness proofs.
Every accelerated path must establish the same frozen theory judgment and exact
request binding as the preceding level; no trusted fast mode.

| Level | Replacement for explicit work | Required evidence |
|---|---|---|
| C0 | Explicit derivation tree/DAG | Base-check soundness |
| C1 | Renaming, substitution, context bookkeeping | Sound scoped operations |
| C2 | Small-step equality traces | Each trace implies judgmental equality |
| C3 | Weak-head evaluation | Sound result and typing/equality |
| C4 | Universe solver | Entailment in the upstream level relation |
| C5 | Cofibration solver/restriction | Sound under the actual face theory |
| C6 | Conversion/reflection, optionally NbE | Acceptance implies equality; completeness only if proved |
| C7 | Signature/native computation | Operation-specific fidelity and admission |
| C8 | Hash-consing, shared derivations, memoization | Cache-hit soundness, exact structural identity and closure |
| C9 | Chunked/incremental/parallel evaluation | Verified chunks compose to base acceptance |
| C10 | Compiled verified checker/tactics | Executable correspondence; tactics still emit checked evidence |

Memo keys include theory/environment identity, binding and face contexts,
normalized inputs, expected type, opacity/scope, and policy. A hash hit alone is
not equality. Partition at admitted declarations/blocks and verify linking.
Retain slow reference expansion for small cases.

Measure export/raw/shared/expanded nodes, proof and derivation sizes, generation
and independent-check time, peak RSS, cold/warm cache, workers, and MMB limits on
recorded hardware. Fuel/memory exhaustion stays inconclusive. Set release budgets
only after real Phase-5 baselines; no speedup claim without measurements.

### Phase 7 -- Exact Rattle whole-program MIR verdict

Reuse the pinned bootstrap/recheck integration rather than building a new
frontend. Its `Build.Result.Wanted` is `IsVerified` for the selected target,
limits, crates, main and claim, conjoined with backend `Meets` hints. Certify the
actual `Final.theorem`, not the `Final.is_proved` unit marker or printed output.
The upstream proved-kernel theorem does not cover sealing; record that limit.

Capture independently constructed claims, fresh MIR/caches, quoted modules,
configuration, and exact theorem/dependency identities. Implement a narrow
export adapter or independent whole-item decoding as required. If MIR quotation
or serialization remains temporarily trusted, label only a checked quoted-MIR
result, not strict MIR.

E7 is a small supported whole program with exact linked MIR and main claim.
Changed MIR, main, type-depth, weaker claim, stale cache, or same-name/different
body dependencies must fail. A helper theorem is not a whole-program verdict;
source-to-MIR fidelity and ELF behavior are not yet covered.

### Phase 8 -- Backend refinement bound to exact executable bytes

Check the whole `Wanted`/`Meets` path and backend definitions. Prefer a certified
concrete computation of the small backend, linking and serialization, with the
resulting bytes exactly equal to the supplied ELF, connected to the checked
refinement theorem. Translation validation against a proved x86/Linux model is
an alternative only with its own soundness theorem; it is not a shortcut.

Bind code/data bytes, entry/link metadata, MIR, claim, configuration, model
version, and host/resource hypotheses. Hash comparison alone does not connect a
compiler computation to its theorem. E8 mutates each byte/claim/config/MIR and
reuses the old proof: non-success. Report modeled Linux/x86 assumptions,
signals, syscalls, resource failures and stack behavior. Without concrete
compilation evidence stop at REFINEMENT, not EXECUTABLE.

### Phase 9 -- Larger workloads and compiler recheck

Run three separately scoped case studies, with claims frozen independently:

- **exprc:** independently construct the expression AST and interpreter value,
  check the compiler contract and concrete compilation/byte binding. The CLI
  parser's correctness is not implied by memory safety. Runtime `-21` is only a
  smoke test; include actual Ready/Correct/Prints and I/O/resource hypotheses.
- **zlib:** check compressor/decompressor contracts against the reference model,
  roundtrip and documented size/error conditions. Do not claim RFC conformance,
  all malformed-input behavior, ratios, performance, or unproved CLI I/O.
- **compiler recheck:** check the actual claim on `cut.mir`, backend proof, and
  exact rechecked binary. Do not include stages 2–5, ordinary stage binaries,
  foreign AnTT code, source lowering, or every produced binary without evidence.

Record per-workload claims, assumptions, unsupported rules, proof sizes, memory,
time, and failures. Compiler-size checking can follow small end-to-end releases;
there is no blanket Rattle-verified label.

### Phase 10 -- Local-first/WASM, Milawa Lisp, and verified execution

Package the independent MM0 verifier for offline browser/worker use with exact
spec parsing, streaming/chunking, cancellation, progress, and resource limits.
Native and browser runs must check identical roots and reports; cancellation or
OOM is not success. Publisher signatures attest origin, not theorem validity.

A future verified Milawa Lisp/compiler can host reusable substitution, DAG,
arithmetic and checker components, but is not a prerequisite for MM0 proof
checking. Start with a small checker IR/compositional semantics; prove concrete
code and compiler/target correspondence before awarding CHECKER-BINARY. Until
then WASM is portable proof checking, not a formally verified browser/runtime.

### Phase 11 -- Semantic foundations and self-verification

Separately construct/reuse a model or relative interpretation for the supported
dependent/cubical theory with actual universes, cofibrations, data/HITs, sealing,
and native semantics. Prove each rule preserves validity and state all ambient
foundation/universe assumptions. Do not claim PA proves its own consistency or
that the arithmetic metatheory automatically covers full AnTT.

Version any logical extension and require a conservative-extension or model
argument. Reuse MM0 verifier-formalization and verified compiler/runtime work to
reduce the implementation TCB only where actual proofs exist. Reproducible
bootstrap/self-application is useful but does not replace those theorems.
Older packages replay under their exact frozen theory.

## Milestones and release evidence

| Milestone | Completion criterion | Status / principal risk |
|---|---|---|
| A -- minimal demo (0–2) | Real exported typed theorem independently checked with substitutions detected | A0/A1 done; A2 next. Encoding and proof-generation ergonomics |
| B -- actual AnTT library (3–6) | Cubical/signature/sealed/native closure under explicit policy, practical accelerated levels | Full rule fidelity, native correctness, proof explosion |
| C -- Rattle MIR (7) | One genuine whole-program claim bound to exact MIR | Artifact capture and quotation correctness |
| D -- executable (8) | Exact ELF has an instantiated checked behavior theorem | Concrete certified codegen/linking/evaluation |
| E -- larger workloads (9) | exprc/zlib/compiler case reports and scaled verification | Size, memory, MMB/runtime limits |
| F -- deploy/harden (10–11) | Portable independent checking; separately proved runtime/model where complete | Verified runtime/compiler and cubical metatheory |

Prioritize B and C over reproducing Lean verification or implementing Rattle's
frontend. Useful derivation proofs need not wait for full normalization or a
semantic model, but their narrower meaning must remain explicit.

## End-to-end acceptance matrix

Every positive starts at original bytes and binds exact claim/body/policy. Every
negative fails at the intended layer, including well-formed repacks with valid
recomputed hashes.

| Test | Positive evidence | Required paired negatives |
|---|---|---|
| E1 | Real identity export, exact raw/annotated derivation | Bad binder/type/root/dependency/admission; malformed backref; renamed repack |
| E2 | Polymorphic/dependent application, substitution and level/conversion derivation | Wrong level/argument, invalid shift, stale annotation |
| E3 | Paths, transport, diagonal systems, face/boundary derivation | Bad endpoint/overlap/tube/face/scope |
| E4 | Records, Nat/Vec, HIT elimination, sealing | Negative recursion, wrong index/boundary, unauthorized unfold |
| E5 | Native arithmetic/string and real library closure | Overflow, malformed literal, missing body, axiom laundering |
| E6 | Accelerated roots with identical base claims | False cache, face/theory/policy/context swap, forged evaluation |
| E7 | Exact `IsVerified` for linked MIR and claim | Changed MIR/main/limits/weaker claim |
| E8 | Backend/refinement instantiated on exact ELF | Changed code/data/entry/MIR/config |
| E9a | exprc AST/value/compile contract and byte binding where proved | Wrong AST/value/ELF; unproved parser link |
| E9b | zlib reference/roundtrip under documented conditions | Wrong decoded data, missing precondition, unsupported assembly |
| E9c | Rechecked compiler's actual claim and binary at fixed config | Ordinary stage binary or different MIR substituted |
| E10 | Same offline native/browser root and report | Cancellation, tampering, stale chunks; binary label only with execution proof |
| E11 | Relative validity/consistency and checked runtime link if completed | Unauthorized logical/rule extension |

## CI, release security, and performance policy

- Normal CI checks locks, rule coverage, Rust tests/lint, fixed-base and proof
  reproduction, parser-enabled MM0 positive/negative controls, and exact claims.
- Differential CI compares upstream kernels as a test oracle and triages every
  disagreement as spec, upstream bug, checker bug, unsupported feature, or limit.
- Adversarial CI includes grammar/byte mutations, recomputed hashes,
  name/dependency/admission swaps, scope collisions, truncation, decompression
  and resource limits, and request substitution. Producers are untrusted.
- Coverage reports use the full pinned-rule denominator and checked declaration
  closure, not just implemented-rule or code-execution coverage.
- Releases contain exact request/spec/proof IDs, human-readable claim and
  assumptions, upstream provenance, and verification instructions that work
  without producer toolchains or network access.
- Large/nightly runs record hardware, commits, fuel/memory/time, cold/warm cache,
  workers, proof size, and independent-check cost. Distributed chunks compose
  only through checked linkage. Timeout is not logical rejection.

## Pinned sources and research inputs

Read implementation sources at the commits in `upstream.lock`, not moving branch
heads. Primary inputs are:

- Rattle/AnTT `antt/docs/export-format.md`, `kernel/theory.md`,
  `kernel/theory-index.md`, `kernel/theory-universe.md`, `kernel/theory-data.md`,
  `kernel/raw-terms.md`, `kernel/wire.md`, `kernel/lowering-contract.md`,
  `kernel/signatures.md`, `kernel/sealed.md`, `kernel/interface.md`, and
  `native-extensions.md`; the export vectors in `antt/crates/antt-export/tests/`.
- Rattle's `rattle/bootstrap/recheck/README.md`, `recheck.sh`, and `Result.antt`,
  plus the MIR guarantee and backend-refinement documents. These provide an
  integration skeleton and exact claims, not trusted certificates.
- MM0's `mm0.md`, `mm0-c/` and MMB format documentation, and `examples/` Peano,
  `peano_hex`, MM0 and verifier sources. The verifier-correctness and x86/MMC
  projects are reuse candidates only where their actual proof coverage applies.
- Davis and Myreen, [The Milawa proof checker](https://www.cl.cam.ac.uk/~mom22/2015-jar-milawa.pdf),
  for the verified checker hierarchy and practical execution model.
- Sterling and Angiuli, [Normalization for Cubical Type Theory](https://arxiv.org/abs/2101.11479),
  and Cavallo and Harper, [Higher Inductive Types in Cubical Computational Type Theory](https://arxiv.org/abs/1801.01568),
  as techniques to compare against AnTT, not automatic AnTT models.
- The [Andromeda extensible type-checking algorithm](https://arxiv.org/abs/2103.07397)
  and [finitary type theories](https://arxiv.org/abs/2112.00539) for intrinsic
  rule presentations and modular checker design. Lean/Aeneas can help discover
  invariants but is not an operational dependency or certificate.

## Immediate design review and next steps

The next review should approve the E2 raw/annotated application and substitution
judgments before broad implementation. Suggested order: dependent application;
scoped shift/substitution/weakening proofs; explicit conversion; universe
certificates; E2 profile/version and real fixtures; paired base/accelerated
evidence and attacks. `docs/HOWTO.md` gives concrete commands and a seven-step
A2 backlog; `docs/LEARNINGS.md` records the implementation traps to avoid.

The first-review artifacts remain `upstream.lock`, `spec/rules.csv`,
`docs/TRUST_BOUNDARY.md`, `docs/DISCREPANCIES.md`, `fixtures/e1/`, `mm1/`,
`spec/`, `src/`, `tests/`, and `scripts/`. Stop before generalizing substitution,
conversion, or cubical machinery if the E2 review exposes an encoding mismatch.
