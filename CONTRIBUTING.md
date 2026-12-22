# Contributing

For ordinary bugs, include a minimal synthetic example. Follow [SECURITY.md](SECURITY.md) for private reports.

1. Read the [2+2 equations](reed_solomon_erasure/specs/StripeCode.antt),
   the [general recovery conditions](reed_solomon_erasure/specs/Complete.antt) and the
   [contracts](reed_solomon_erasure/src/lib.rt). Preserve the accepted inputs and the guarantees for callers.
2. Explain any difference from
   [reed-solomon-erasure 6.0.0](https://docs.rs/reed-solomon-erasure/6.0.0/reed_solomon_erasure/).
   The Rust crate provides an interoperability reference. Keep the mathematics independent of its implementation.
3. Extend the comparison test with both normal and exceptional cases. Show that the proof fails after a
   deliberate change to a value covered by the new contract. Restore the code before the final build.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux and report its output. During development,
   `bazel run //reed_solomon_erasure:reed_solomon_erasure.dev` shows open goals. A successful
   `bazel build //...` gives the verdict. There is no hosted CI.

Avoid unsafe code, axioms and unchecked targets. Use a short commit subject such as
`Check reconstruction with two missing data shards`. New contributions are under
[GPL-3.0-only](LICENSE). Preserve notices and record imported material in [THIRD_PARTY.md](THIRD_PARTY.md).
