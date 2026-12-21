// Copyright 2026 The reed-solomon-erasure-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use crate::{ReedSolomon, encode, reconstruct, verify};
use std::hint::black_box;
use std::time::Instant;

fn measure(n: usize, rounds: usize) {
    let rs = ReedSolomon::new(2, 2).unwrap();
    let mut a = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    for i in 0..n {
        a.push((i % 251) as u8);
        b.push(((i * 97 + 3) % 256) as u8);
    }
    let (p, q) = encode(&rs, &a, &b);
    assert!(verify(&rs, &a, &b, &p, &q));
    let original = reconstruct(&rs, &p, &q);
    assert!(original.0 == a && original.1 == b);
    let mut write = u64::MAX;
    let mut check = u64::MAX;
    let mut read = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(encode(black_box(&rs), black_box(&a), black_box(&b)));
        }
        write = write.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(verify(black_box(&rs), black_box(&a), black_box(&b), black_box(&p), black_box(&q)));
        }
        check = check.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(reconstruct(black_box(&rs), black_box(&p), black_box(&q)));
        }
        read = read.min(start.elapsed().as_nanos() as u64);
    }
    let count = rounds as u64;
    println!("{} bytes: encode {} ns verify {} ns reconstruct {} ns", n, write / count, check / count, read / count);
}

pub fn all() {
    measure(64, 20000);
    measure(4096, 1000);
    measure(65536, 80);
}
