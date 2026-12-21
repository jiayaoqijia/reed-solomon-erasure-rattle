// Copyright 2026 The reed-solomon-erasure-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use reed_solomon_erasure::ReedSolomon;

fn word(input: &[u8], at: &mut usize) -> usize {
    *at += 2;
    input[*at - 2] as usize + input[*at - 1] as usize * 256
}

fn shard<'a>(input: &'a [u8], at: &mut usize, n: usize) -> &'a [u8] {
    let start = *at;
    *at += n;
    &input[start..*at]
}

fn keep(mask: usize, bit: usize, row: &[u8]) -> Option<&[u8]> {
    if mask & bit != 0 { Some(row) } else { None }
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let input = std::fs::read(&path).unwrap();
    let mut at = 0;
    let mut passed = 0usize;
    let mut failed = 0usize;
    let rs = ReedSolomon::new(2, 2).unwrap();
    while at < input.len() {
        let n = word(&input, &mut at);
        let a = shard(&input, &mut at, n);
        let b = shard(&input, &mut at, n);
        let p = shard(&input, &mut at, n);
        let q = shard(&input, &mut at, n);
        let expected = word(&input, &mut at);
        let (first, second) = rs.encode(a, b).unwrap();
        assert!(first.as_slice() == p && second.as_slice() == q);
        assert!(rs.verify(a, b, p, q).unwrap());
        let mut changed = q.to_vec();
        changed[n - 1] ^= 1;
        assert!(!rs.verify(a, b, p, &changed).unwrap());
        assert!(rs.reconstruct(Some(a), Some(b), Some(p), Some(&changed)).is_none());

        for mask in 0usize..16 {
            let result = rs.reconstruct(keep(mask, 1, a), keep(mask, 2, b), keep(mask, 4, p), keep(mask, 8, q));
            let success = (expected >> mask) % 2 != 0;
            let correct = match result {
                None => !success,
                Some(rows) => {
                    success && rows.0.as_slice() == a && rows.1.as_slice() == b
                        && rows.2.as_slice() == p && rows.3.as_slice() == q
                }
            };
            if correct {
                passed += 1;
            } else {
                failed += 1;
                println!("failure at byte {}, mask {}", at, mask);
            }
        }
    }
    // Additional shape and consistency checks specific to the port.
    assert!(ReedSolomon::new(1, 2).is_none());
    assert!(ReedSolomon::new(2, 3).is_none());
    assert!(rs.encode(&[], &[]).is_none());
    assert!(rs.encode(&[1], &[2, 3]).is_none());
    assert!(rs.verify(&[0], &[0], &[0], &[]).is_none());
    assert!(rs.reconstruct(None, None, Some(&[]), Some(&[])).is_none());
    assert!(rs.reconstruct(Some(&[0]), None, None, Some(&[1, 2])).is_none());
    assert!(rs.reconstruct(Some(&[0]), Some(&[0]), Some(&[1]), None).is_none());
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed != 5120 {
        std::process::exit(1);
    }
}
