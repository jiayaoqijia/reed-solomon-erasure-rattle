# What the proofs show

The [specification](reed_solomon_erasure/specs/StripeCode.antt) defines a systematic storage code with
two data shards A, B and two parity shards P, Q. The [contracts](reed_solomon_erasure/src/lib.rt)
cover all inputs to the four public operations.

## From the field to one column

A byte is a polynomial over GF(2). Bit 0 is the constant term. Addition is XOR. Multiplication by X
shifts the coefficients left. If bit 7 was set, reduce the carry modulo
`X⁸ + X⁴ + X³ + X² + 1` by adding `0x1d` to the low byte in the field. In the specification this is
`twice`. Multiplication by X + 1 is `three`, the XOR of a byte with its double.

For each column take a and b from the two data shards. Write d = a + b with field addition. The unique
linear polynomial through (0, a) and (1, b) is f(t) = a + td. Evaluating at the field elements represented
by bytes 2 and 3 gives p = a + 2d and q = a + 3d = b + 2d. These are exactly the functions used by
`parity`. Equivalently, the Rust crate forms the rows (1, t) for t = 0, 1, 2, 3 and multiplies them by
the inverse of the first two rows. For two data shards that 2×2 matrix is its own inverse. Its product
with the column (a, b) is (a, a + b), the coefficients above.

The choice of modulus, evaluation points and correspondence to the Rust matrix are human-reviewed.
The proof works directly with the byte functions. It does not assume a field theorem, a matrix inversion
algorithm or the contents of an inverse table.

| Surviving pair | Computation |
|:--|:--|
| A, B | Both data bytes are present. |
| A, P | Divide a + p by 2 for d, then add a to d for b. |
| A, Q | Divide a + q by 3 for d, then add a to d for b. |
| B, P | Divide b + p by 3 for d, then add b to d for a. |
| B, Q | Divide b + q by 2 for d, then add b to d for a. |
| P, Q | Their sum is d. Add 2d to p and to q to get a and b. |

The [inverse table proofs](reed_solomon_erasure/proofs/Lib.antt) evaluate a finite predicate on the two
actual 256-entry constants. It checks that looking up the product returns the original byte for every
possible argument, including zero. A separate induction extracts the fact at any requested byte.
The other identities follow from XOR cancellation and associativity.

## From one column to all shards

`Code` requires equal, positive lengths and both parity equations at every position. The
[loop invariant](reed_solomon_erasure/proofs/Invariants.antt) relates every pair of bytes already
written to its corresponding input column. Each pass adds one column. The decreasing measure is
the number of unprocessed columns.

The [list lemmas](reed_solomon_erasure/specs/Lemmas.antt) show that a fixed data pair determines both
parity shards and that the two restored lists equal the original data. In both arguments, equal lengths
and agreement at every in-bounds position imply equality of lists.

`Completion` means at least two input shards are available, the four output shards form a codeword
and every supplied shard agrees with the corresponding output. The two reconstruction guarantees are

1. Every returned stripe satisfies `Completion`.
2. For every stripe satisfying `Completion`, the result is that exact stripe.

Together these imply uniqueness and rejection whenever no completion exists. In particular, if any zero,
one or two shards are removed from a valid stripe, that same stripe still satisfies `Completion`.
The [worked caller](example/proofs/Lib.antt) instantiates the theorem after removing both data shards.

## What must be trusted

- To conclude that recovered bytes are the **original** ones, the supplied shards must be the correct
  survivors from one encoded stripe in the specified order. Two wrong but well-shaped survivors can
  determine a different codeword. A parity check cannot authenticate provenance.
- The verified scope is the Rattle library and the contract of the example's `recover` function.
  Its `main` prints the result. Tests and benchmarks supply evidence on particular runs. Rust, Cargo
  and the upstream crate are unnecessary for the library proof.
- A successful build relies on Rattle's definitions of programs, source translation, AnTT, toolchain
  bootstrap, build system and caches, and the x86-64 Linux model. Resource exhaustion including stack
  overflow can abort execution. Termination assumes a responsive kernel and no starvation.
- The [Rattle threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  describes the assumptions and known gaps. No audit or claim about disk persistence, timing, memory
  budgets or hardware faults is implied.
