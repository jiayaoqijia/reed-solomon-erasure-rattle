// Copyright 2026 The reed-solomon-erasure-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Replay the complete stripes and survivor masks from tests/shard_oracle.

use reed_solomon_erasure::ShardCodec;

fn word(input: &[u8], at: &mut usize) -> usize {
    *at += 2;
    input[*at - 2] as usize + input[*at - 1] as usize * 256
}

fn same(actual: &[Vec<u8>], stripe: &[&[u8]]) -> bool {
    if actual.len() != stripe.len() {
        return false;
    }
    for i in 0..stripe.len() {
        if actual[i].as_slice() != stripe[i] {
            return false;
        }
    }
    true
}

// The port also rejects a supplied shard inconsistent with the others.
// Rust's reconstruct alone does not check this property.
fn invalid() {
    assert!(ShardCodec::new(0, 0).is_none());
    assert!(ShardCodec::new(0, 1).is_none());
    assert!(ShardCodec::new(1, 0).is_none());
    assert!(ShardCodec::new(256, 1).is_none());
    assert!(ShardCodec::new(1, 256).is_none());
    assert!(ShardCodec::new(129, 128).is_none());
    assert!(ShardCodec::new(usize::MAX, 1).is_none());
    assert!(ShardCodec::new(1, usize::MAX).is_none());

    let codec = ShardCodec::new(2, 2).unwrap();
    let a: &[u8] = &[11];
    let b: &[u8] = &[22];
    let long: &[u8] = &[11, 22];
    assert!(codec.encode(&[]).is_none());
    assert!(codec.encode(&[a]).is_none());
    assert!(codec.encode(&[a, b, a]).is_none());
    assert!(codec.encode(&[&[], &[]]).is_none());
    assert!(codec.encode(&[a, long]).is_none());
    assert!(codec.verify(&[a, b, a]).is_none());
    assert!(codec.verify(&[a, b, a, b, a]).is_none());
    assert!(codec.verify(&[a, b, a, &[]]).is_none());
    assert!(codec.verify(&[&[], &[], &[], &[]]).is_none());
    assert!(codec.verify(&[a, b, long, b]).is_none());
    assert!(codec.reconstruct(&[Some(a), Some(b), None]).is_none());
    assert!(codec.reconstruct(&[Some(a), Some(b), None, None, None]).is_none());
    assert!(codec.reconstruct(&[None, Some(a), None, Some(long)]).is_none());
    assert!(codec.reconstruct(&[Some(a), Some(b), Some(&[]), None]).is_none());
    assert!(codec.reconstruct(&[Some(a), Some(b), None, Some(long)]).is_none());
    assert!(codec.reconstruct(&[Some(&[]), None, None, Some(&[])]).is_none());

    // A 3+3 all-zero stripe with a single flipped byte. Test a changed
    // member of the decoding sample and a changed extra survivor.
    let other = ShardCodec::new(3, 3).unwrap();
    let z: &[u8] = &[0];
    let x: &[u8] = &[1];
    assert!(other.reconstruct(&[Some(x), None, Some(z), None, Some(z), Some(z)]).is_none());
    assert!(other.reconstruct(&[Some(z), None, Some(z), None, Some(z), Some(x)]).is_none());
}

fn main() {
    invalid();
    let path = std::env::args().nth(1).unwrap();
    let input = std::fs::read(&path).unwrap();
    let mut at = 0;
    let mut stripes = 0usize;
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut recoveries = 0usize;
    while at < input.len() {
        let k = word(&input, &mut at);
        let m = word(&input, &mut at);
        let width = word(&input, &mut at);
        let masks = word(&input, &mut at);
        let n = k + m;
        let codec = ShardCodec::new(k, m).unwrap();
        assert!(codec.data_shards() == k);
        assert!(codec.parity_shards() == m);
        let mut stripe: Vec<&[u8]> = Vec::new();
        for _ in 0..n {
            stripe.push(&input[at..at + width]);
            at += width;
        }
        let encoded = codec.encode(&stripe[..k]).unwrap();
        assert!(same(&encoded, &stripe));
        assert!(codec.verify(&stripe).unwrap());

        for mask in 0..masks {
            let success = input[at] == 1;
            at += 1;
            let mut survivors = Vec::new();
            for i in 0..n {
                let bit = (input[at + i / 8] >> (i % 8)) & 1;
                survivors.push(if bit == 1 { Some(stripe[i]) } else { None });
            }
            at += (n + 7) / 8;
            let correct = match codec.reconstruct(&survivors) {
                None => !success,
                Some(rows) => success && same(&rows, &stripe),
            };
            if correct {
                passed += 1;
                if success {
                    recoveries += 1;
                }
            } else {
                failed += 1;
                println!("mismatch at {}+{}, mask index {}", k, m, mask);
            }
        }

        // Verification and reconstruction must both inspect the final byte.
        let mut changed = stripe[n - 1].to_vec();
        changed[width - 1] ^= 1;
        let mut bad = Vec::new();
        let mut supplied = Vec::new();
        for i in 0..n {
            let row = if i == n - 1 { changed.as_slice() } else { stripe[i] };
            bad.push(row);
            supplied.push(Some(row));
        }
        assert!(!codec.verify(&bad).unwrap());
        assert!(codec.reconstruct(&supplied).is_none());
        stripes += 1;
    }
    println!("shard_test: {} passed, {} failed", passed, failed);
    println!("{} stripes, {} exact recoveries", stripes, recoveries);
    if stripes != 46 || passed != 3312 || failed != 0 || recoveries != 1952 {
        std::process::exit(1);
    }
}
