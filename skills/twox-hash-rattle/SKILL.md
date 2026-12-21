---
name: twox-hash-rattle
description: "Use when hashing bytes with XXH32 or XXH64 in Rattle, porting seeded twox-hash calls, or proving a stream digest equals the one-shot digest."
license: GPL-3.0-only
---

# twox-hash-rattle

Use this library for non-cryptographic fingerprints. Avoid it for authenticating data, storing passwords or defending
a hash table against adversarial keys. The project is unaudited research.

## Integration

Use x86-64 Linux and Rattle revision `3237c1496`. Follow the repository's [quickstart](../../README.md#quickstart).
The Bazel module is `twox_hash_rattle`. Depend on `@twox_hash_rattle//twox_hash` and import
`twox_hash::{XxHash32, XxHash64}`.

Choose the width by protocol. Truncating XXH64 will generally give the wrong XXH32. For a whole slice use
`XxHash64::oneshot(seed, data)` or `XxHash32::oneshot(seed, data)`. Match the seed type to the digest width.
For a stream, construct with `with_seed`, call `write` for each slice in order, then `finish`. These are inherent
methods. Empty writes are allowed. Reading a digest leaves the stream available for further writes.
Use `finish_32` for a native `u32`. The 32-bit hasher's `finish` widens the result to `u64`.

No XXH3, serialization, random seeding, builder or `std::hash::Hasher` implementation is provided.
If the user needs one of those, explain the gap.

## Contracts

The names below live in `Rattle.twox_hash.specs`. Replace 64 by 32 for the other width.

| Call | Equation |
|:--|:--|
| `oneshot(seed, data)` | `result ≡ xxh64 seed data.now` |
| `with_seed(seed)` | `result ≡ new64 seed` |
| `write(bytes)` | `self.new ≡ write64 bytes.now self.old` |
| `finish()` | `result ≡ digest64 self.now` |

Use `write64-append a b state` followed by `digest64-new seed (a ++ b)` from
`Rattle.twox_hash.specs.Lemmas`. [The executable example](../../example/src/main.rt) and its
[proof](../../example/proofs/Lib.antt) show this for two arbitrary slices at both widths.

## Validation

Iterate with `bazel run //twox_hash:twox_hash.dev`. Confirm a verdict with `bazel build //...` and exit status 0.
Run the pinned Rust oracle and comparison as described in the README. Keep equality contracts and totality intact.
The proof establishes equality to the formal definition. Crate agreement is tested. It supplies no guarantee about
collisions or running time.
