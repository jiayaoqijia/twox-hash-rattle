# Sources and licenses

## twox-hash

The names, signatures and behavior of the byte hashing API follow
[twox-hash 2.1.5](https://github.com/shepmaster/twox-hash/tree/0222275b9e2faaa0a09eead8057753609ff891d1).
Copyright 2015 Jake Goulding. The [MIT license](licenses/twox-hash/LICENSE.txt) is included.
The example uses the seed, message and XXH64 result from its documentation. Cargo fetches this version for the
Rust oracle and benchmark. This repository contains no vendored Rust implementation.

## xxHash

Yann Collet's [xxHash specification, version 0.2.0](https://github.com/Cyan4973/xxHash/blob/e626a72bc2321cd320e953a0ccf1584cad60f363/doc/xxhash_spec.md)
supplies the algorithms, constants and little-endian conventions. The AnTT definitions and Rattle implementations
of these algorithms were written for this project.

## Rattle ports

* [murmur3-rattle](https://github.com/jiayaoqijia/murmur3-rattle/tree/e14dcb47f90362b73c47068a9945a3ad1f169361),
  copyright 2026 The murmur3-rattle Authors, GPL-3.0-only. The generic block loop, buffer management,
  little-endian helpers, streaming lemmas and related proof steps in `twox_hash/` adapt that port. Its build,
  project and documentation templates, example proof pattern, vector harness and benchmark informed these files.
* Its `put` and proof trace back to
  [bs58-rattle](https://github.com/jiayaoqijia/bs58-rattle/tree/0d062e51cac48c3aa7c715f6b856bf10e7f70557)
  and openssl-rattle, copyright 2026 The openssl-rattle Authors, GPL-3.0-only. No OpenSSL code is included.
* The input generator `tests/vector_test/src/bytes.rs` comes from murmur3-rattle, adapted there from
  [siphasher-rattle](https://github.com/jiayaoqijia/siphasher-rattle/tree/0342246a42e5133f481375a6981efe2ab8ceedb1),
  copyright 2026 The siphasher-rattle Authors, GPL-3.0-only. Its SplitMix64 is by Sebastiano Vigna, public domain.

## Toolchain

[Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
are separate dependencies under Apache-2.0. Built binaries include code from the Rattle standard library.
