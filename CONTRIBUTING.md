# Contributing

Use the [quickstart](README.md#quickstart) on x86-64 Linux. Report sensitive issues according to
[SECURITY.md](SECURITY.md).

* Check changes against the pinned xxHash definition and twox-hash API. Keep the hash definitions independent of the
  buffer layout. Add a regression test for a bug and include its input and seed.
* Preserve existing guarantees and caller domains. Keep the library total and free of unsafe code, proof exemptions
  and axioms.
* For iteration, run `bazel run //twox_hash:twox_hash.dev`. A verdict requires `bazel build //...` to exit with 0.
* Run the Rust oracle and the vector comparison. If changing performance, run both benchmark drivers.
* Include the commands, machine, compiler revision and results in the pull request. Mention any checks you omitted.
  There is no CI.

A contribution is licensed under [GPL-3.0-only](LICENSE). Include copyright and SPDX lines on new sources.
Credit material from other projects in [THIRD_PARTY.md](THIRD_PARTY.md) and include the required licenses.
