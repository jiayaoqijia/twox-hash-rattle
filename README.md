<p align="center">
  <img src="docs/logo.svg" width="112" alt="Four lanes converge on a checked digest" />
</p>

<h1 align="center">twox-hash-rattle</h1>

<p align="center">
  <strong>XXH32 and XXH64 for byte slices and streams, with machine-checked proofs</strong><br />
  A Rattle port of <a href="https://docs.rs/twox-hash/2.1.5/twox_hash/">twox-hash 2.1.5</a>
</p>

<p align="center">
  <a href="#formal-verification"><img alt="Proofs checked" src="https://img.shields.io/badge/proofs-checked-brightgreen" /></a>
  <img alt="No unsafe code" src="https://img.shields.io/badge/unsafe-none-brightgreen" />
  <img alt="No axioms" src="https://img.shields.io/badge/axioms-none-brightgreen" />
  <a href="#tests"><img alt="42,552 checks passed" src="https://img.shields.io/badge/checks-42%2C552-blue" /></a>
  <img alt="Linux x86-64" src="https://img.shields.io/badge/platform-Linux%20x86--64-blue" />
  <a href="LICENSE"><img alt="GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-a42e2b" /></a>
  <a href="#security"><img alt="Research, unaudited" src="https://img.shields.io/badge/status-unaudited-orange" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a> · <a href="#use-it-with-an-ai-model">AI skill</a> · <a href="#faq">FAQ</a>
</p>

> [!WARNING]
> This is unaudited research built with a preview compiler. Do not use it in production.
> Both hashes are non-cryptographic. A matching digest cannot establish that two inputs are identical.

When a message arrives in pieces, the caller can hash each piece as it arrives. The proof shows that the final
number equals the digest of the concatenated bytes, even when a cut splits a word or a stripe. Only a partial
stripe needs buffering. The [example](example/src/main.rt) also reads the current digest without ending the stream.

```rust
use twox_hash::{XxHash32, XxHash64};

let a = XxHash32::oneshot(1234, b"some bytes");
let mut h = XxHash64::with_seed(1234);
h.write(b"some ");
h.write(b"bytes");
assert!(h.finish() == 0xeab5_5659_a496_d78b);
println!("XXH32 {:08x}  XXH64 {:016x}", a, h.finish());
```

| Claim | Evidence |
|:--|:--|
| Every seed and slice give the corresponding formal XXH32 or XXH64 digest | **Proved** |
| Any finite sequence of writes gives that same digest for the concatenation | **Proved** |
| Library calls terminate without panic or out-of-bounds access | **Proved** under Rattle's model |
| Agreement with the Rust crate | **Tested** on 40,341 inputs and seeds |
| Throughput and latency | **Measured** on one Linux machine |
| Collision resistance, input authenticity or protection against hash flooding | **No guarantee** |

## Features

- The one-shot path reads complete stripes directly from the input.
- Streams have fixed-size storage. After a write, at most 15 bytes are pending for XXH32 or 31 for XXH64.
- An empty write is valid. A digest can be read repeatedly and more input can follow.
- Both widths use little-endian loads and return unsigned integers. Neither needs a heap allocation.

## Quickstart

Use x86-64 Linux with AVX2, GCC, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk) as `bazel`.
The [Rattle build instructions](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
cover the one-time compiler setup. If Rattle is already built at the pinned commit, start at the second clone.
The last two commands use Cargo to produce expected answers and Bazel to check them.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/twox-hash-rattle.git
cd twox-hash-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/xxh.txt)
bazel run //tests/vector_test -- "$PWD/tests/vectors/xxh.txt"
```

The example prints `XXH32 92f68bd9  XXH64 eab55659a496d78b`. The comparison ends with
`vector_test: 42552 passed, 0 failed`.

For another Rattle project, add the `twox_hash_rattle` Bazel module using a local path override pointing to this
checkout. Keep the `rattle` module pinned as in [MODULE.bazel](MODULE.bazel). Include
`@twox_hash_rattle//twox_hash` among your target's dependencies.

## Formal verification

[XXHash.antt](twox_hash/specs/XXHash.antt) translates Yann Collet's
[xxHash specification 0.2.0](https://github.com/Cyan4973/xxHash/blob/e626a72bc2321cd320e953a0ccf1584cad60f363/doc/xxhash_spec.md)
into arithmetic on natural numbers and lists of bytes. It defines a whole-message answer separately from the
[stream state](twox_hash/specs/Stream.antt). The implementation shares its loop over complete stripes between
the one-shot and streaming paths.

```mermaid
flowchart LR
    code["Rattle functions and contracts"] --> goals["Proof obligations"]
    spec["AnTT hash definition"] --> goals
    goals --> checker{"AnTT"}
    answers["Loop invariants and proofs"] --> checker
    checker -->|All closed| pass["Verified build"]
    checker -->|Open goal| fail["Build fails"]
    style pass fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
    style fail fill:#ffe3e3,stroke:#c92a2a,color:#16213a
```

### What is proved

For XXH64, take arbitrary byte lists `a` and `b`, seed `s` and stream model `h`.
[Two lemmas](twox_hash/specs/Lemmas.antt) capture the argument.

| Lemma | Equation |
|:--|:--|
| `write64-append` | `write64 b (write64 a h) ≡ write64 (a ++ b) h` |
| `digest64-new` | `digest64 (write64 a (new64 s)) ≡ xxh64 s a` |

The same laws hold for XXH32. The first lemma can be applied repeatedly, including when either list is empty.
The second identifies the result with the definition used in the one-shot contract.
The [example proof](example/proofs/Lib.antt) combines them for two arbitrary slices of each width.

### What the proofs rest on

The formal definitions, Rattle front end and execution model, AnTT checker, toolchain and build caches form the
trust boundary. A proof cannot detect an incorrect translation of the standard into AnTT. The Rust comparison checks
that translation on concrete examples. Resource exhaustion is outside the guarantee. See [SOUNDNESS.md](SOUNDNESS.md).

### What it took

Excluding comments and blank lines, the library has 466 lines of Rattle, 81 of contracts, 187 of specification
and 560 of proof, including the streaming laws. The library uses no unsafe code, proof exemptions or added axioms.

## Design

```mermaid
flowchart TD
    input["Bytes from this write"] --> join["Complete any buffered stripe"]
    saved["Previous suffix"] --> join
    join -->|Full stripes| lanes["Four independent lane updates"]
    join -->|Short suffix| tail["Keep fewer than 16 or 32 bytes"]
    lanes --> accum["Four accumulators"]
    accum -->|At least one stripe| combine["Combine rotated words"]
    seed["Seed"] -->|No complete stripe| short["Add prime 5"]
    combine --> len["Add low bits of total length"]
    short --> len
    tail --> final["Mix remaining words and bytes"]
    len --> final
    final --> out["Avalanche and return digest"]
    style lanes fill:#d0ebff,stroke:#1971c2,color:#16213a
    style out fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
```

A stripe is 16 bytes in XXH32 and 32 in XXH64. XXH64 applies four additional merge rounds when combining the
accumulators. After the length is added, XXH64 consumes eight-byte words before its optional four-byte word.
Both widths mix the remaining bytes individually.

A separate flag remembers whether at least one stripe has been processed. Even after the byte count wraps at
2^64, a long stream still goes through accumulator convergence. Both stripe sizes divide 2^64, so the low bits
of the count always locate the first unused buffer slot.

## API

| Method | `XxHash32` | `XxHash64` |
|:--|:--|:--|
| `oneshot(seed, data)` | `u32` seed and result | `u64` seed and result |
| `with_seed(seed)` | Empty stream with `u32` seed | Empty stream with `u64` seed |
| `default()` | Seed zero | Seed zero |
| `seed()` | Original `u32` | Original `u64` |
| `write(bytes)` | Append a byte slice | Append a byte slice |
| `total_len()` | Count modulo 2^64 | Count modulo 2^64 |
| `total_len_32()` | Count modulo 2^32 | — |
| `finish_32()` | Current `u32` digest | — |
| `finish()` | Same digest widened to `u64` | Current `u64` digest |

## What is missing

XXH3, random seeding, serialization, hash builders and the standard `Hasher` trait are outside this port.
`write` and `finish` are inherent methods. This library defines wrapping counts explicitly. The Rust crate
increments a `u64` and uses it to choose the short-input path. Agreement beyond a 64-bit counter wrap is
outside the Rust comparison.

[The xxhash library in rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/xxhash)
also offers one-shot XXH64. It is an independent implementation.

## Use it with an AI model

The [skill](skills/twox-hash-rattle/SKILL.md) covers integration, selecting a digest width and composing the
streaming lemmas. Plugin metadata is in [.claude-plugin](.claude-plugin).

## Layout

| Directory | Contents |
|:--|:--|
| [twox_hash/src](twox_hash/src) | Rattle code and contracts |
| [twox_hash/specs](twox_hash/specs) | Mathematical definitions and public lemmas |
| [twox_hash/proofs](twox_hash/proofs) | Loop invariants and answers to proof obligations |
| [example](example) | Checked two-slice callers and a small executable |
| [tests](tests) | Rust reference and Rattle vector runner |
| [bench](bench) | Shared timing loop and Rust driver |

## Tests

The [oracle](tests/oracle/src/main.rs) pins twox-hash 2.1.5. It generates 40,340 cases from four seeds per
input pattern, five patterns and 2,017 lengths including repeats. It compares each Rust one-shot result with a
streamed result. The Rattle runner compares both widths and checks intermediate reads against the input prefix.
A further streamed case repeats a 4,194,305-byte block 1,024 times, crossing the 32-bit counter boundary.

The runner adds 2,211 internal comparisons, one for every split of each length from 0 through 65, with an empty
write at each split. It also asserts both zero-seed empty-message digests. The total is 42,552 passed and 0 failed.

### Planted bugs

We changed one implementation detail at a time, keeping the contracts fixed. The build rejected all 22 changes
below. In each case a return equation or a value needed to prove it failed. Restoring the code let both widths
build again. Two earlier counter edits also changed the proof's field names. They are excluded from the count.

| Width | Changes checked separately | Count |
|:--|:--|--:|
| Both | Substitute a fixed seed in `oneshot` and in `with_seed` | 4 |
| Both | Read an accumulator as the seed or always return length zero | 4 |
| Both | Flip the low bit of the added length or use a constant length at finish | 4 |
| Both | Shift the final avalanche by one bit too little | 2 |
| XXH32 | Wrong initial prime, stripe rotation, or four-byte tail prime | 3 |
| XXH32 | Report only 31 length bits or flip one bit while widening the digest | 2 |
| XXH64 | Repeat the second accumulator during merge, clear the stripe flag, or rotate an eight-byte tail by 28 | 3 |

## Benchmarks

Best of nine batches in nanoseconds per message. The last row per width includes initialization, all 64 writes
and a digest read. The machine was a 2.20 GHz Intel Xeon running x86-64 Linux. Both builds use the same timing loop
and inputs, with `black_box` to discourage optimization. Rattle uses O3. Rust 1.97.1 uses release mode with LTO and one
codegen unit.
The final column adds AVX2, which the Rattle target already assumes.

| Width | Bytes | Rattle | Rust | Rust + AVX2 |
|:--|--:|--:|--:|--:|
| XXH32 | 4 | 7.98 | 6.41 | 4.78 |
| | 15 | 11.25 | 11.33 | 11.42 |
| | 32 | 14.56 | 11.65 | 11.03 |
| | 1,024 | 322.36 | 221.83 | 196.57 |
| | 1,048,576 | 339,307.30 | 223,155.02 | 198,128.30 |
| | 64 × 13 | 1,374.02 | 775.15 | 773.12 |
| XXH64 | 4 | 10.62 | 5.26 | 5.28 |
| | 15 | 13.22 | 11.07 | 11.25 |
| | 32 | 13.33 | 13.54 | 13.62 |
| | 1,024 | 105.71 | 111.28 | 105.68 |
| | 1,048,576 | 108,582.02 | 99,804.35 | 99,533.47 |
| | 64 × 13 | 518.91 | 564.24 | 630.50 |

XXH32 took about 71% longer than Rust with AVX2 on 1 MiB and 78% longer in the streaming case.
XXH64 took about twice as long on four bytes and 9% longer on 1 MiB. It was faster on the 64-write case.
Timings vary with the host and load.

```bash
bazel run //bench
cargo run --release --manifest-path bench/rust/Cargo.toml
RUSTFLAGS="-C target-feature=+avx2" cargo run --release --manifest-path bench/rust/Cargo.toml
```

## FAQ

**Can I truncate XXH64 to compute XXH32?** The two algorithms have different word sizes, constants and final
mixes. Choose the variant required by the consumer.

**Can I continue after reading the digest?** Yes. Both finish methods borrow the stream immutably.

**What if the data is hostile?** Treat matching digests as candidates and compare the actual data. Choose a
different design for authentication or resistance to adversarial collisions.

## Security

See [SECURITY.md](SECURITY.md) for private reporting and intended use.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) lists the checks expected for changes.

## License and credits

[GPL-3.0-only](LICENSE). Yann Collet designed xxHash. Jake Goulding's Rust crate supplies the comparison.
See [THIRD_PARTY.md](THIRD_PARTY.md) for the upstream licenses and credits for shared Rattle code.
