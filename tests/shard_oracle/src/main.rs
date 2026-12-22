// Copyright 2026 The reed-solomon-erasure-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Produce reference stripes and check the upstream decoder on every recorded mask.

use reed_solomon_erasure::galois_8::ReedSolomon;
use std::collections::BTreeSet;
use std::io::{self, Write};

fn masks(k: usize, n: usize) -> BTreeSet<Vec<u8>> {
    let mut out = BTreeSet::new();
    if n <= 8 {
        for bits in 0..(1usize << n) {
            out.insert(vec![bits as u8]);
        }
    } else {
        // Straddle the recovery threshold. Include shards at both ends of
        // the field as well as a deterministic, scattered sample.
        let mut order: Vec<_> = (0..n).collect();
        let mut state = (k * 257 + n) as u32;
        for i in (1..n).rev() {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            order.swap(i, state as usize % (i + 1));
        }
        for count in [0, k - 1, k, k + 1, n - 1, n] {
            for sequence in [(0..n).collect(), (0..n).rev().collect(), order.clone()] {
                let mut mask = vec![0u8; n.div_ceil(8)];
                for i in &sequence[..count] {
                    mask[i / 8] |= 1 << (i % 8);
                }
                out.insert(mask);
            }
        }
    }
    out
}

fn emit(out: &mut impl Write, k: usize, m: usize, width: usize) -> (usize, usize) {
    let n = k + m;
    let rs = ReedSolomon::new(k, m).unwrap();
    let mut stripe = vec![vec![0; width]; n];
    let mut seed = 0x4f3f_c56du32 ^ ((k * 256 + m) as u32);
    for (i, row) in stripe[..k].iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *x = if n == 2 {
                j as u8 // every byte as the sole data symbol
            } else if j == 0 {
                i as u8
            } else if j == 1 {
                0
            } else {
                (seed >> 16) as u8
            };
        }
    }
    rs.encode(&mut stripe).unwrap();
    assert!(rs.verify(&stripe).unwrap());

    // Four little-endian u16s, n rows, then one success byte and a
    // little-endian bitmap of present rows for each reconstruction.
    let choices = masks(k, n);
    for field in [k, m, width, choices.len()] {
        out.write_all(&u16::try_from(field).unwrap().to_le_bytes()).unwrap();
    }
    for row in &stripe {
        out.write_all(row).unwrap();
    }
    let mut recovered = 0;
    for mask in &choices {
        let mut rows: Vec<_> = stripe.iter().enumerate().map(|(i, row)| {
            (mask[i / 8] & (1 << (i % 8)) != 0).then(|| row.clone())
        }).collect();
        let present = rows.iter().flatten().count();
        let ok = rs.reconstruct(&mut rows).is_ok();
        assert_eq!(ok, present >= k);
        if ok {
            recovered += 1;
            for (actual, expected) in rows.iter().zip(&stripe) {
                assert_eq!(actual.as_ref().unwrap(), expected);
            }
        }
        out.write_all(&[u8::from(ok)]).unwrap();
        out.write_all(mask).unwrap();
    }
    stripe[n - 1][width - 1] ^= 1;
    assert!(!rs.verify(&stripe).unwrap());
    (choices.len(), recovered)
}

fn main() {
    let mut out = io::BufWriter::new(io::stdout());
    let mut shapes = Vec::new();
    for n in 2..=8 {
        for k in 1..n {
            shapes.push((k, n - k, match n { 2 => 256, 3 => 1, _ => 17 }));
        }
    }
    shapes.extend([
        (3, 6, 4097), (8, 2, 1023), (7, 6, 64), (13, 4, 65),
        (16, 15, 33), (16, 16, 32), (33, 30, 11), (8, 56, 15),
        (80, 47, 5), (12, 116, 11), (65, 64, 7), (239, 15, 3),
        (127, 128, 9), (1, 255, 31), (2, 254, 19), (128, 128, 5),
        (254, 2, 3), (255, 1, 3),
    ]);
    let mut total = 0;
    let mut recovered = 0;
    for &(k, m, width) in &shapes {
        let (count, success) = emit(&mut out, k, m, width);
        total += count;
        recovered += success;
    }
    out.flush().unwrap();
    eprintln!("{} stripes, {total} masks, {recovered} recoveries, {} insufficient", shapes.len(), total - recovered);
}
