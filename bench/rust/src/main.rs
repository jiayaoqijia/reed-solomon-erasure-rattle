// Copyright 2026 The reed-solomon-erasure-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use reed_solomon_erasure::galois_8::ReedSolomon;
#[path = "../../src/times.rs"]
mod times;

type Pair = (Vec<u8>, Vec<u8>);
type Stripe = (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>);

fn encode(rs: &ReedSolomon, a: &[u8], b: &[u8]) -> Pair {
    let [mut p, mut q] = [vec![0; a.len()], vec![0; a.len()]];
    rs.encode_sep(&[a, b], &mut [&mut p, &mut q]).unwrap();
    (p, q)
}

fn verify(rs: &ReedSolomon, a: &[u8], b: &[u8], p: &[u8], q: &[u8]) -> bool {
    rs.verify(&[a, b, p, q]).unwrap()
}

fn reconstruct(rs: &ReedSolomon, p: &[u8], q: &[u8]) -> Stripe {
    let mut shards = [None, None, Some(p.to_vec()), Some(q.to_vec())];
    rs.reconstruct(&mut shards).unwrap();
    let [a, b, p, q] = shards;
    (a.unwrap(), b.unwrap(), p.unwrap(), q.unwrap())
}

fn main() {
    times::all();
}
