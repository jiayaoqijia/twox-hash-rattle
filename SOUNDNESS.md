# Scope of verification

Read the contracts in [src](twox_hash/src) with the definitions in [specs](twox_hash/specs).
The independent review step is comparing [XXHash.antt](twox_hash/specs/XXHash.antt) with the
[xxHash description](https://github.com/Cyan4973/xxHash/blob/e626a72bc2321cd320e953a0ccf1584cad60f363/doc/xxhash_spec.md).
AnTT checks the connection from the contracts to the formal definitions. Human judgment is still needed to decide
whether those definitions describe the intended algorithm.

## Covered behavior

For each width, the one-shot contract equates the result to the mathematical digest of the supplied seed and byte
list. This includes the empty slice. The implementation uses four accumulators and the low 32 or 64 bits of the
length. A separate Boolean records whether any complete stripe has been processed.

The [stream model](twox_hash/specs/Stream.antt) retains the accumulators, the exact remaining bytes, and a count
modulo 2^64. A write takes all possible stripes from the old remainder followed by the new input. This division
into complete stripes and a suffix is unique. A read computes the digest from that state and leaves it intact.

[The lemmas](twox_hash/specs/Lemmas.antt) prove that two writes equal a write of their concatenation, for every
starting model and pair of lists. Repeated use joins any finite sequence of writes. Applying the fresh-stream
lemma then gives exactly the one-shot definition. The [example](example/proofs/Lib.antt) proves both statements
at a two-slice call site. The proof remains valid across counter wraps because both stripe sizes divide 2^64 and
the flag stays set after a complete stripe.

The library is total. Its contracts require no restrictions on a caller's seed, length, contents or cut positions.
There is no unsafe code, foreign interface, custom axiom or proof exemption. The checks apply to the x86-64 Linux
target. The executable examples and Rattle test drivers also go through the build. Console output, parsing and the
drivers' assertions have no functional correctness contract. Cargo programs are outside the proof.

## Limits and trust

* Agreement with Rust is measured on the [test set](README.md#tests). The proof does not compare implementations.
* No guarantee covers collisions, uniformity, resistance to adversarial inputs, timing or resource consumption.
* Running out of stack, memory or other resources can end a program. Totality is subject to Rattle's execution model.
* The contracts, AnTT checker, Rattle front end and semantics, standard library, build system and caches must be
  trusted. The machine must behave as modeled. A source translation error could change the program being proved.
* Rattle is a research preview with known limitations. See its
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
  No independent audit has been performed.

Use the [quickstart](README.md#quickstart) to check the project. The normal Bazel build must exit with 0.
A developer target only helps diagnose proof errors.
