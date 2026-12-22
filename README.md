<p align="center"><img src="docs/logo.svg" width="128" alt="Four storage shards"></p>
<h1 align="center">reed-solomon-erasure-rattle</h1>

<p align="center">
  <img src="https://img.shields.io/badge/GF%28256%29-up%20to%20256%20shards-28548a" alt="GF(256), up to 256 shards">
  <img src="https://img.shields.io/badge/recovery-proved-208054" alt="Recovery proved">
  <img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only">
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#api">API</a> · <a href="#benchmarks">Benchmarks</a> · <a href="SOUNDNESS.md">Assumptions</a>
</p>

> [!WARNING]
> Research only. This code is unaudited and unsuitable for production. Keep independent backups.

Store `k` data shards with `m` parity shards. **Any `k` intact shards recover the entire stripe**,
even when all surviving shards are parity. Mark losses with `None` and supply only intact rows.
A 10+4 stripe can lose any four rows. An extra row conflicting with the reconstruction causes
the call to fail. With exactly `k` rows, silent corruption can pass undetected.

`ShardCodec` accepts all positive counts with `k + m ≤ 256`. The proofs cover encoding valid
inputs, accepting valid stripes and recovering from known erasures. Rejection of malformed or
inconsistent input is tested. The specialized `ReedSolomon` API still accepts only 2+2.

This [Rattle](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
port targets the GF(256) backend of
[reed-solomon-erasure 6.0.0](https://docs.rs/reed-solomon-erasure/6.0.0/reed_solomon_erasure/).
The Rust crate serves as a comparison for tests and benchmarks. Its
[upstream repository](https://github.com/rust-rse/reed-solomon-erasure/issues/88) is seeking maintainers.

This specialized 2+2 [example](example/src/main.rt) discards **both data shards**. The proof shows that the first two
outputs equal the originals for every pair of nonempty inputs of the same length.

```rust
use reed_solomon_erasure::{ReedSolomon, Stripe};
ghost { from Rattle.reed_solomon_erasure.specs use Code, Fits };

/// Remove both data shards and recover them using just the parity shards.
#[total]
pub fn recover(rs: &ReedSolomon, a: &[u8], b: &[u8]) -> Option<Stripe>
    requires { Fits a.now b.now }
    ensures {
        (s : _) × (result ≡ Some s) × (s.0 ≡ a.now) × (s.1 ≡ b.now) × Code s
    }
{
    let (p, q) = rs.encode(a, b)?;
    rs.reconstruct(None, None, Some(p.as_slice()), Some(q.as_slice()))
}
```

| Evidence | Scope |
|:--|:--|
| Proved for `ShardCodec` | Valid counts, exact encoding, acceptance of valid stripes, exact recovery from any sufficient set of intact rows and preservation of every supplied row on success. |
| Proved for `ReedSolomon` | The 2+2 parity equations, verification, exact recovery and rejection when no valid completion exists. |
| Tested for `ShardCodec` | Rejection of malformed shapes, insufficient survivors and inconsistent parity. Agreement with the Rust implementation. |
| Compared with Rust | 3,312 masks over 46 layouts and 5,120 specialized 2+2 cases. |
| No claim | Identifying corrupt rows, authenticating the data or validating storage hardware. |

## Features

- Arbitrary nonempty, equal-length byte shards. No padding or block multiple is required.
- Separate parity generation and verification. The data inputs remain untouched.
- A missing shard is `None`. Recovery returns a complete stripe in storage order or rejects the inputs.
- Each row beyond the first `k` survivors must agree with the reconstruction.

## Quickstart

Use x86-64-v3 Linux with Git, Bazelisk, rustup and Rust 1.97. See the
[compiler bootstrap instructions](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source).
Building the compiler can take hours. Skip those steps if the pinned revision is already built.
Keep the two repositories side by side.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/reed-solomon-erasure-rattle.git
cd reed-solomon-erasure-rattle
bazel build //... --jobs=6
bazel run //example --jobs=6
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/data
bazel run //tests/vector_test --jobs=6 -- "$PWD/tests/vectors/data"
cargo run --release --manifest-path tests/shard_oracle/Cargo.toml > tests/vectors/shards.bin
bazel run //tests/shard_test --jobs=6 -- "$PWD/tests/vectors/shards.bin"
```

The example prints `Recovered [1, 2, 3] and [4, 5, 6]`.
The comparisons print `vector_test: 5120 passed, 0 failed` and `shard_test: 3312 passed, 0 failed`.

## Formal verification

`ShardCodec` treats each byte column as a polynomial of degree less than `k`. The storage
index is the evaluation point. For data at positions `0..k` (excluding `k`), the first `k`
evaluations reproduce those bytes. The remaining evaluations are parity.

```mermaid
flowchart LR
    A["k intact rows at distinct positions"] --> B["Interpolate each byte column"]
    B --> C["Agree at k points"]
    C --> D["Equal at every storage position"]
    D --> E["Recover data and parity"]
```

The specialized 2+2 code uses direct equations for the six possible survivor pairs.

```mermaid
flowchart TD
    A["Byte polynomial modulo 0x11d"] --> B["Parity at points 2 and 3"]
    B --> C["Inverse equations for the six survivor pairs"]
    C --> D["Column invariant across arbitrary lengths"]
    D --> E["Agreement at every position implies equal shards"]
    E --> F["Completion theorem for every loss pattern"]
    F --> G["Caller recovers both missing data shards"]
    classDef checked fill:#d8f5e6,stroke:#24855d,color:#16213a
    class G checked
```

### What is proved

For `ShardCodec::encode`, [`Data`](reed_solomon_erasure/specs/Systematic.antt) requires
exactly `k` byte rows of equal positive width. Encoding must then succeed and return all
`k + m` evaluations of their interpolating polynomial. For `ShardCodec::verify`, the `Full`
condition means the supplied rows are the evaluations of one such polynomial in every
column. In this case verification must return `Some(true)`.

For `ShardCodec::reconstruct`, [`Known`](reed_solomon_erasure/specs/Complete.antt)
requires `k + m` slots, at least `k` present rows, and agreement of every present row
with the same stripe of positive width. The [contract](reed_solomon_erasure/src/lib.rt)
then guarantees success and exact equality of all returned rows with that stripe.
For any input, even outside `Known`, success preserves every supplied row and the row count.
This leaves open the converse question of exactly when the general decoder rejects input.
The [proof notes](SOUNDNESS.md) trace the selection, interpolation and recovery steps.

For `ReedSolomon`, the [mathematical definition](reed_solomon_erasure/specs/StripeCode.antt) describes a stripe as four lists.
`Code` means that all lengths agree and are positive, and each pair of parity bytes satisfies the two
field equations. `Completion` adds two conditions. At least two shards must be available, and every
available shard must match the corresponding list.

| Operation | Contract |
|:--|:--|
| `new` | Succeeds exactly for two data shards and two parity shards. |
| `encode` | Produces parity satisfying `Code`. Failure means empty or unequal inputs. |
| `verify` | Returns `None` exactly for invalid shape, and `Some(true)` exactly for a valid stripe. |
| `reconstruct` | Returns a given stripe if and only if that stripe is a `Completion`. |

The last equivalence gives both recovery and refusal. Dropping up to two shards of a valid stripe leaves a
completion, namely that stripe. If the inputs admit no completion, the implementation must reject them.
This includes fewer than two survivors and inconsistent additional rows.

### What the proofs rest on

The [proof](reed_solomon_erasure/proofs/Lib.antt) checks both inverse tables at all 256 byte inputs.
It combines those calculations with XOR identities and the
[list lemmas](reed_solomon_erasure/specs/Lemmas.antt). A verified build checks the program and its dependencies.
The development target gives no verdict.

A human must review the correspondence between the field definition, storage format and the Rust crate.
The result relies on AnTT, Rattle, the build chain and the machine model. Resource exhaustion can abort
execution. See [SOUNDNESS.md](SOUNDNESS.md).

## Design

`ShardCodec` scans the input in index order, selecting the first `k` available rows. It copies
those rows and computes interpolation weights for each other position. The same weights apply
to every byte column in that row. A conflict with an extra survivor returns `None`. For a large
stripe, allow space for the entire owned output as well as the original inputs.

### Specialized 2+2 equations

At one position the data bytes are a and b. The unique linear polynomial through (0, a) and (1, b) is
`f(t) = a + t(a + b)` in GF(256). The parity bytes are `f(2)` and `f(3)`. Addition is XOR. Multiplication
by 2 shifts the bits and reduces the carry using `0x1d`. The two parity bytes differ by `a + b` in the
field. Their sum therefore recovers the slope even when both data shards are gone.

```mermaid
flowchart LR
    S["A, B, P, Q, each present or missing"] --> C{"At least two?"}
    C -->|no| X["None"]
    C -->|yes| D["Choose two survivors in storage order"]
    D --> E["Recover both data columns"]
    E --> F["Regenerate both parity columns"]
    F --> G{"All supplied rows agree?"}
    G -->|yes| H["Complete stripe"]
    G -->|no| X
```

All six choices of survivors are covered. [SOUNDNESS.md](SOUNDNESS.md) gives the equations for each pair.

## API

### Configurable shard counts

`ShardCodec::new(k, m)` returns `Option<ShardCodec>`. Both counts must be positive and their
sum at most 256. Read the counts with `data_shards()` and `parity_shards()`.
`Shards` is `Vec<Vec<u8>>` in storage order, data first.

| Call | Input | Result |
|:--|:--|:--|
| `codec.encode(data)` | `&[&[u8]]` with `k` rows | `Option<Shards>` with all `k + m` rows |
| `codec.verify(rows)` | `&[&[u8]]` with `k + m` rows | `None` for malformed shape, otherwise `Some(true)` or `Some(false)` for agreement |
| `codec.reconstruct(slots)` | `&[Option<&[u8]>]` with `k + m` slots | `Option<Shards>` with the full stripe |

Keep missing slots in place. For 3+2, `[None, Some(b), None, Some(p), Some(q)]` uses
positions 1, 3 and 4. Passing a shorter list would lose the evaluation points.

### Specialized 2+2 API

The [library](reed_solomon_erasure/src/lib.rt) also exposes `ReedSolomon`, `Pair` and `Stripe`.
A pair contains two owned byte vectors. A stripe contains four, always in order A, B, P, Q.

| Call | Result |
|:--|:--|
| `ReedSolomon::new(2, 2)` | `Option<ReedSolomon>` |
| `rs.encode(a, b)` | `Option<Pair>` containing P and Q |
| `rs.verify(a, b, p, q)` | `Option<bool>` for a full stripe |
| `rs.reconstruct(a, b, p, q)` | `Option<Stripe>` with all four rows |

`encode` and `verify` take byte slices. `reconstruct` takes four optional byte slices. An empty slice is
present and invalid. The Rust API accepts generic mutable shard containers and reports separate error kinds.
Both APIs borrow inputs and allocate owned outputs. Only the specialized API uses fixed arity.

## What is missing

The port omits GF(2¹⁶), generic field types, streaming, explicit SIMD and in-place
repair. It always checks extra survivors for consistency. Rust's reconstruction may leave inconsistent
present shards alone. With exactly `k` survivors there is no extra parity check to distinguish a corrupt
input from a different stripe. The caller must know which shards are missing.

## AI skill

The [skill](skills/reed-solomon-erasure-rattle/SKILL.md) covers dependency setup, storage order and
the proof of a caller. The [plugin manifest](.claude-plugin/plugin.json) describes it.

## Layout

| Path | Contents |
|:--|:--|
| `reed_solomon_erasure/src/` | Implementation and public contracts |
| `reed_solomon_erasure/specs/` | Column equations, complete stripes and list lemmas |
| `reed_solomon_erasure/proofs/` | Table checks, interpolation, invariant and code proofs |
| `example/` | A verified caller using only the parity shards |
| `tests/` | Rust oracle and comparison executable |
| `bench/` | Shared timing loop and the two adapters |

## Tests

The [configurable oracle](tests/shard_oracle/src/main.rs) tries every loss pattern for every
layout with 2 through 8 total shards. Larger layouts sample masks around the recovery threshold,
including five layouts at 256 total shards. The [replay](tests/shard_test/src/main.rs) compares
encoded bytes and all reconstructed rows with Rust. Of 3,312 masks, 1,952 recovered exactly and
1,360 had too few survivors. Separate assertions cover invalid counts and widths, an altered last
byte and conflicts in both selected and extra rows.

The [Rust oracle](tests/oracle/src/main.rs) encodes 320 stripes. The first 256 cover all 65,536 possible
data byte pairs. Another 64 exercise lengths from 1 through 4,097 bytes, including boundaries around
64, 128, 256 and 4,096. For each stripe, Rust runs all 16 masks and checks every successful reconstruction
against the original four shards. It records the original bytes, parity and success mask.

The [comparison program](tests/vector_test/src/main.rs) checks the parity and verification result,
then compares success and every returned byte for each mask. The count includes 3,520 successful
recoveries and 1,600 refusals. Separate assertions exercise unequal lengths, empty rows, an altered last
byte and conflicting survivors.

### Planted bugs

For the specialized 2+2 code we changed one value at a time and rebuilt the library. Twelve changes were refused by a contract
or by a proof over a wrong value. The originals built again after restoration.

| Operation | Changes |
|:--|:--|
| Layout | Require three data shards. |
| Encoding | Swap inputs, use `0x1b` for reduction, use A in both parity expressions, or append the wrong column. |
| Verification | Compare the first or second parity row with the wrong supplied row. |
| Recovery | Choose the wrong survivor pair, slope, inverse table, survivor for comparison, or output order. |

An earlier attempt to change the divisor also changed a proof step's name. We excluded that run
and substituted the wrong inverse table while keeping the step names intact.

For the configurable code, seven changes during development and two more after connecting
the recovery theorem failed on an open goal or an incorrect value. Both unmodified controls
built in each round.

| Operation | Changes |
|:--|:--|
| Counts | Reject a total of 256, allow zero data rows, or return the data count for the parity count. |
| Interpolation | Replace a coefficient with one, always evaluate at zero, or omit the last column. |
| Recovery | Append an empty row, require more than `k` selected rows, or record every selected index as one. |

We excluded two additional failures involving a missing proof field and an unsuccessful tactic.

## Benchmarks

These earlier measurements cover the specialized 2+2 API only.

Best of nine runs in nanoseconds per stripe on an Intel Xeon at 2.20 GHz, x86-64 Linux.
Both Rust 1.97.1 columns use release mode, LTO, one code generation unit and the default crate features.
The last column also enables AVX2 to match Rattle's instruction set. No optional C backend was used.

| Bytes per shard | Operation | Rattle | Rust | Rust + AVX2 |
|--:|:--|--:|--:|--:|
| 64 | Encode | 81 | 422 | 493 |
| 64 | Verify | 119 | 550 | 636 |
| 64 | Recover | 208 | 767 | 914 |
| 4,096 | Encode | 705 | 13532 | 13493 |
| 4,096 | Verify | 935 | 15132 | 14009 |
| 4,096 | Recover | 1407 | 16055 | 14090 |
| 65,536 | Encode | 10858 | 250076 | 219880 |
| 65,536 | Verify | 16578 | 253340 | 225841 |
| 65,536 | Recover | 28519 | 380723 | 361539 |

The [shared timing loop](bench/src/times.rs) creates the codec outside the timer. Encoding returns two
new parity vectors. Verification receives four valid shards. Recovery receives only the parity slices
and returns four owned vectors. The timings include allocation and dropping the results. Rust reuses
its decoding matrix cache. The Rattle implementation specializes the loop for this fixed layout.

The fixed layout took less time on each of these cases. The reference supports many shard counts
and field types. These timings were taken on a shared VM and can vary with load. They measure these
in-memory calls and say nothing about disk throughput.

```bash
bazel run //bench --jobs=6
cargo run --release --manifest-path bench/rust/Cargo.toml
RUSTFLAGS="-C target-feature=+avx2" cargo run --release --manifest-path bench/rust/Cargo.toml
```

## FAQ

**Can I replace a missing shard with an empty slice?** Use `None`. A present, empty row violates the length rule.

**Why does a reconstruction return the entire stripe?** A caller can verify or store the result directly.
The contract relates every supplied row to the corresponding output, including parity rows.

**Can I detect corruption with exactly `k` surviving rows?** Any `k` nonempty rows of the same
width in distinct slots determine a codeword. Establish that the survivors belong to the original
stripe before relying on the recovered data.

## Security

Please [report vulnerabilities privately](SECURITY.md). Use only synthetic examples.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the build, comparison and review steps.

## License and credits

New work is under [GPL-3.0-only](LICENSE). Thanks to the reed-solomon-erasure contributors for the Rust
reference implementation. [THIRD_PARTY.md](THIRD_PARTY.md) records the version, revision and license.
