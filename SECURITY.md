# Security

This is an unaudited research project. Do not deploy it in production. Only the current commit on `main` receives
fixes.

## Intended use

XXH32 and XXH64 are non-cryptographic hashes. Use them to fingerprint ordinary data. A seed selects an initial
state. It does not authenticate the data or guarantee protection against deliberately colliding keys. Compare the
original data whenever a collision would affect correctness.

## Reporting a vulnerability

Use [private vulnerability reporting](https://github.com/jiayaoqijia/twox-hash-rattle/security/advisories/new).
Include the commit, Rattle version, the smallest input and sequence of calls you can share, and the observed result.
Leave sensitive input out of public issues.

Report out-of-bounds access, a panic in a total function, a violation of the specification, or a gap in the contracts
or proofs. See [SOUNDNESS.md](SOUNDNESS.md) for the limits of the verification. For a vulnerability in Rattle or AnTT,
follow [Rattle's reporting instructions](https://github.com/anthropics/rattle/security).
