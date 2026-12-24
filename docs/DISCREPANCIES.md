# Specification and implementation discrepancies

Disagreements among normative AnTT documents, producer behavior, and this
checker are never resolved by silently making the checker more permissive.

| ID | Pinned location | Observation | Resolution / status |
|---|---|---|---|
| D-001 | `antt/docs/kernel/theory-index.md` | The proposal associated J2 with the identity's ordinary function rules. J2 is the framework product; the raw type-level identity uses P1, with R1 classifying raw Pi. | E1 inventory uses T4, P1, J9, and R1 as applicable; J2 is out of profile. |
| D-002 | `antt/docs/kernel/theory-index.md` | T5 is level-expression machinery, C9 concerns proposition symbols, and HV/HU concern V/composite computation. None is an ordinary identity typing rule. | Excluded from the monomorphic E1 profile. |
| D-003 | `antt/crates/antt-export/tests/vectors.rs`, `parts.rs` | The golden `id` is level-polymorphic. The exact monomorphic E1 identity appears in `parts.rs` but has no standalone golden export. | Capture a dedicated real E1 export; do not relabel the existing golden vector. |
| D-004 | `antt/docs/export-format.md` | A definition's name, interface/body pairing, admission, and session completeness are not authenticated by its digests. | Requests bind the complete exact export and selected item fields; upstream hashes are not identity evidence. |
| D-005 | `antt/docs/export-format.md`, initial local MM1 prototype | The first synthetic prototype omitted string-length fields and the Type U64 constant, added a nonexistent body arity, and grouped digests/messages incorrectly. | Corrected before real-capture integration; no prototype assurance claim was made. |
| D-006 | Initial local MM1 prototype | A polymorphic erasure rule could erase any annotated universe to raw Type 0. | Restricted erasure to `atype l0`; independent review is required before generalizing levels. |
| D-007 | Initial local MM1 prototype | Structured `sadd` strings were not definitionally equal to the external flat request, despite having equal byte lists. | Replaced append-based parsing with direct flat `TakeN`/`StrLen` consumption. |
| D-008 | Real-capture MM1 generation | Naive unary normalization of the 5,359-byte length overflowed `norm_num`; this was a producer resource failure, not an MM0 rejection. | Normalized in at most 64-successor chunks with the generic `TakeN_cast` equality rule; no limit or trusted fast path was added. |
| D-009 | Self-hosted CI | Checkout/macOS linker failures preceded proof execution; job-level `container:` was rejected on macOS, and Docker's keychain helper could not run noninteractively. None is a proof/specification rejection. | Checkout uses the selected ref/current action; the macOS runner uses explicit `docker run` in the pinned Linux image and an isolated credential-helper-free `DOCKER_CONFIG` for the public image. |
| D-010 | `antt-core` kernel selection | The proved kernel is Linux-only, so `--kernel both` is not a portable CI command. | Linux retains the successful both-kernel differential; macOS records new-only. MM0 assurance does not depend on either oracle. |
| D-011 | Linux container Rust setup | The image's active toolchain was named `1.100.1`, so installing clippy for `stable` left the active toolchain without it. | Install clippy and rustfmt for the active toolchain; all Rust tests had already passed before this setup failure. |
| D-012 | CI producer binary paths | Release AnTT built successfully, but capture looked in `antt/target` while `CARGO_TARGET_DIR` had redirected the binaries. | Normalize the target path and derive `ANTT_EXPORT`/`ANTT_CORE` from it. This was an orchestration path error, not a producer or proof rejection. |
| D-013 | Proof attack runner | Fresh release proof verification passed, then the attack script used the default `target/debug` CLI path. | Resolve the attack CLI from `CARGO_TARGET_DIR` and test the script with an explicit override. |
