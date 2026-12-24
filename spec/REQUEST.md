# E1 request and formal byte binding

All integers are unsigned little-endian. `str` and `bytes` contain a U64 length
followed by exactly that many bytes. The request is not JSON and is not derived
from a producer digest.

## Request version 1

| Field | Encoding |
|---|---|
| magic | 16 bytes `ANTT-MM0-REQUEST` |
| version | U32 `1` |
| profile | U8 `1` (E1) |
| policy | U8 `0` (strict) |
| item number | U32 |
| root name | `str`, printable ASCII in the formal E1 profile |
| whole export | `bytes` |
| expected interface message | `bytes` |
| expected body message | `bytes` |
| end | no trailing bytes |

The expected messages must be byte-identical to the selected definition's
messages. The export must be a clean whole session with exactly `item + 1`
definitions, numbered consecutively. Earlier definitions are parsed but are not
in the selected dependency closure. The root has admission 1 and exactly two
zero U32 values in `beside` (no level parameters or mentions).

## Selected AnTT messages

The interface is `str "antt def iface"`, U32 level arity zero, one raw term
stream, byte 255, and no trailing bytes. The body is `str "antt def body"`, one
raw term stream, byte 255, and no trailing bytes; there is **no body arity
field**.

E1's formal raw decoder accepts only:

- Var: tag 1, U32 de Bruijn index;
- Type 0: tag 5, U64 constant zero, U32 summand count zero;
- Pi: tag 6 followed by domain and codomain streams;
- Lam: tag 7 followed by the body stream.

Back-references and all other tags are outside this first formal profile, even
though the bounded Rust capture reader validates completed-node back-references
for diagnostics. The accepted E1 raw type and body are exactly
`Pi(Type 0, Pi(Var 0, Var 1))` and `Lam(Lam(Var 0))`.

## MM0 statement and parser representation

The final theorem contains a right-nested `peano_hex` string of every request
byte. `TakeN` consumes one character at a time and `StrLen` measures literal
prefixes, so parsing does not depend on string append associativity, hashes, or
host serialization. The fixed specification and the proof use the same flat
representation. `TakeN_cast` is the generic equality-substitution rule used to
normalize large indices in chunks of at most 64 successors; it adds no parsing
or typing conclusion beyond replacing equal natural-number indices.

The two 32-byte producer digest fields per definition are consumed as opaque
bytes. Rust checks their SHA-256 consistency as a schema diagnostic, but MM0 does
not compute SHA-256 and does not use the digests as identity evidence. Exact
request bytes, message bytes, item identity, erasure, and typing are checked by
the MM0 derivation.
