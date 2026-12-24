# Trust boundary and assurance labels

## Current result

The checked fixture earns **DERIVATION (E1 profile)**: an MM0-checked derivation
of one closed identity declaration from exact AnTT export bytes and an exact
external request. The evidence is the reproducible artifact and successful
parser-enabled verification in `fixtures/e1/proof/`, not repository metadata or
producer output.

## Trusted at this stage

- The MM0 language and independently built C verifier, including its MM0
  specification parser and host execution.
- The reviewed, pinned MM0 declarations encoding the supported AnTT rules and
  byte/request grammar, including the separately reported Peano and `peano_hex`
  arithmetic/string-encoding axioms.
- The caller's request and small deterministic request-to-specification
  comparison. The request identifies exact bytes and the exact expected claim;
  a theorem name alone is not a specification.
- The meaning of the requested AnTT statement and reviewed mapping of numbered
  upstream rules into the E1 profile.

## Explicitly untrusted

- Rattle, both upstream AnTT kernels, elaboration, caches, export generation,
  producer hashes, admissions, and printed `accepted` verdicts.
- This repository's capture and MM1 proof-generation code. Incorrect generators
  can cause failure or denial of service, but must not add an MM0 axiom or change
  the requested statement.
- Differential-kernel results, source hashes, signatures, test executions, and
  benchmark reports.

## E1 profile limits

The formal MM0 term decoder initially covers only the identity's Var/Type-0/Pi/Lam
streams without back-references; the bounded Rust reader additionally validates
completed-node DAG references for capture and negative testing. The dedicated E1
file contains definitions only. Earlier records are parsed for exact layout but
their derivations are not checked, and no general signature/environment-extension
theorem is claimed. Producer SHA-256 fields are checked by Rust as
schema/consistency diagnostics but are not recomputed by the MM0 proof; they are
not treated as identity evidence. Exact request/export bytes and the selected
raw messages are nevertheless bound by the MM0 statement.

## Not established

Full dependent/universe coverage, conversion completeness or termination,
cubical/model consistency, records/data/HITs, sealing, native extensions, MIR or
source fidelity, backend refinement, ELF behavior, browser/runtime correctness,
and correctness of a compiled checker are separate milestones. Resource
exhaustion and timeout are inconclusive, not invalidity proofs.
