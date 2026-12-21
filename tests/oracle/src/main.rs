// Copyright 2026 The reed-solomon-erasure-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use reed_solomon_erasure::galois_8::ReedSolomon;
use std::io::{self, Write};

fn emit(w: &mut impl Write, rs: &ReedSolomon, a: Vec<u8>, b: Vec<u8>) {
    let n = a.len();
    let mut full = vec![a, b, vec![0; n], vec![0; n]];
    rs.encode(&mut full).unwrap();
    assert!(rs.verify(&full).unwrap());
    w.write_all(&(n as u16).to_le_bytes()).unwrap();
    for row in &full {
        w.write_all(row).unwrap();
    }
    let mut answers = 0u16;
    for mask in 0u32..16 {
        let mut survivors: Vec<_> = full.iter().enumerate()
            .map(|(i, row)| (mask & (1 << i) != 0).then(|| row.clone()))
            .collect();
        let success = rs.reconstruct(&mut survivors).is_ok();
        assert_eq!(success, mask.count_ones() >= 2);
        if success {
            for (actual, expected) in survivors.iter().zip(&full) {
                assert_eq!(actual.as_ref().unwrap(), expected);
            }
            answers |= 1 << mask;
        }
    }
    w.write_all(&answers.to_le_bytes()).unwrap();

    full[3][n - 1] ^= 1;
    assert!(!rs.verify(&full).unwrap());
}

fn main() {
    let mut w = io::BufWriter::new(io::stdout());
    let rs = ReedSolomon::new(2, 2).unwrap();
    // Every byte pair in one of 256 columns across 256 stripes.
    for x in 0..=255 {
        emit(&mut w, &rs, vec![x; 256], (0..=255).collect());
    }
    let mut seed = 0x41e3_5c8bu32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as u8
    };
    for i in 0..64 {
        let n = match i {
            0..=32 => i + 1,
            33..=35 => i - 33 + 63,
            36..=38 => i - 36 + 127,
            39..=41 => i - 39 + 255,
            42..=44 => i - 42 + 4095,
            _ => next() as usize * 13 + 1,
        };
        let a = (0..n).map(|_| next()).collect();
        let b = (0..n).map(|_| next()).collect();
        emit(&mut w, &rs, a, b);
    }
    w.flush().unwrap();
}
