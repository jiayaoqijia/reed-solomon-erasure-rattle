---
name: reed-solomon-erasure-rattle
description: "Use and verify systematic 2+2 Reed-Solomon storage recovery in Rattle. Encode two byte shards, verify parity, or recover missing shards from any two survivors."
license: GPL-3.0-only
---

# Two data shards and two parity shards

This is an unaudited research library. Use synthetic data and keep independent backups.

## Include the library

Use x86-64-v3 Linux and Rattle commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`.
For sibling checkouts add these entries to the project's `MODULE.bazel`, once per module.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")
bazel_dep(name = "reed_solomon_erasure_rattle")
local_path_override(
    module_name = "reed_solomon_erasure_rattle",
    path = "../reed-solomon-erasure-rattle",
)
```

Alongside `"@rattle//library/std"`, add `"@reed_solomon_erasure_rattle//reed_solomon_erasure"` to the target's
dependencies. In this repository use `"//reed_solomon_erasure"`.

## Call the library

- Import `reed_solomon_erasure::ReedSolomon`. The constructor accepts exactly `new(2, 2)`.
- Keep the order A, B, P, Q. A and B are nonempty data shards of equal length.
  `rs.encode(a, b)` returns `Some((p, q))` with two new vectors or `None` on invalid lengths.
- Pass four slices to `rs.verify(a, b, p, q)`. Handle `None` for invalid lengths and `Some(false)` for a
  parity mismatch separately.
- Pass four optional slices to `rs.reconstruct`. Use `None` only where a shard is known to be missing.
  A successful result contains the four owned vectors in the original order. All supplied bytes must match them.
- Reject an absent reconstruction. Never infer that an available shard was uncorrupted merely because two
  survivors admit a solution. The caller must identify erasures and establish the provenance of survivors.

## Prove recovery

Follow [the example](../../example/src/main.rt) and [its proof](../../example/proofs/Lib.antt).
Obtain `Code (a, b, p, q)` from the encoder. A proof of `Completion` needs two or more available arguments,
the code relation, and agreement with each present shard. The `exact` clause of `reconstruct` then gives the
entire original stripe, even when both data shards are missing.

Run the [quickstart](../../README.md#quickstart) and build the caller with `bazel build //...`.
The development target helps diagnose open obligations. Only a verified build gives the verdict.
Read [SOUNDNESS.md](../../SOUNDNESS.md) before making a correctness claim.
