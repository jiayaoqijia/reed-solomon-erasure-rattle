// Copyright 2026 The reed-solomon-erasure-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use reed_solomon_erasure::{Pair, ReedSolomon, Stripe};
mod times;

fn encode(rs: &ReedSolomon, a: &[u8], b: &[u8]) -> Pair {
    rs.encode(a, b).unwrap()
}

fn verify(rs: &ReedSolomon, a: &[u8], b: &[u8], p: &[u8], q: &[u8]) -> bool {
    rs.verify(a, b, p, q).unwrap()
}

fn reconstruct(rs: &ReedSolomon, p: &[u8], q: &[u8]) -> Stripe {
    rs.reconstruct(None, None, Some(p), Some(q)).unwrap()
}

fn main() {
    times::all();
}
