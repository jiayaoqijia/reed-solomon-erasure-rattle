# Third-party sources

The new implementation, tests and proofs are under [GPL-3.0-only](LICENSE).

## Rust reference

The operation names and shard order follow the
[GF(256) backend of reed-solomon-erasure 6.0.0](https://docs.rs/reed-solomon-erasure/6.0.0/reed_solomon_erasure/galois_8/).
Copyright 2017 Darren Ldl, 2015–2016 Nicolas Trangez, 2015 Klaus Post and 2015 Backblaze.
The [MIT license](licenses/reed-solomon-erasure/LICENSE) is included.

The crates.io release records revision
[a1ca49d](https://github.com/rust-rse/reed-solomon-erasure/tree/a1ca49de5384445b68ade7d72f31f0379c199943).
Its source archive SHA-256 is `7263373d500d4d4f505d43a2a662d475a894aa94503a1ee28e9188b5f3960d4f`.
The upstream [build script](https://github.com/rust-rse/reed-solomon-erasure/blob/a1ca49de5384445b68ade7d72f31f0379c199943/build.rs)
specifies the field polynomial. The systematic matrix uses the first rows of the Vandermonde matrix,
as described in [SOUNDNESS.md](SOUNDNESS.md).

Cargo downloads this release for both oracles and the benchmark. No Rust implementation code is included here.
The configurable code uses byte evaluation points and checks its power and logarithm tables
against polynomial reduction. The 2+2 implementation specializes the definition to four points. Its inverse tables
are derived from the two byte functions in the specification and checked in the proof.
The upstream project is [seeking maintainers](https://github.com/rust-rse/reed-solomon-erasure/issues/88).

## Build tools

[Rattle and its standard library](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
are under Apache-2.0. They live outside this repository. Programs built here include parts of them.
