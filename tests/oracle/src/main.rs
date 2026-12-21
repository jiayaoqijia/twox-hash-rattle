// Copyright 2026 The twox-hash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Emit seed, pattern, random start, length, repetitions, XXH32 and XXH64 in decimal.
//! One exceptional input is a repeated block spanning the 32-bit length boundary.

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;

use std::hash::Hasher;
use std::io::Write;
use twox_hash::{XxHash32, XxHash64};

fn main() {
    let path = std::env::args().nth(1).expect("vector file");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut rng = bytes::Random { state: 20261221 };
    let mut cases: Vec<_> = (0..=512).chain([65535, 65536, 65537, 1048576]).collect();
    for _ in 0..1500 {
        cases.push((rng.next() % 8192) as usize);
    }
    for len in cases {
        for pattern in 0..5 {
            for seed in [0, 1, u64::MAX, rng.next()] {
                let from = rng.next();
                let data = bytes::bytes(pattern, from, len);
                let short = XxHash32::oneshot(seed as u32, &data);
                let long = XxHash64::oneshot(seed, &data);
                let mut a = XxHash32::with_seed(seed as u32);
                let mut b = XxHash64::with_seed(seed);
                let mut at = 0;
                for end in bytes::cuts(from, len) {
                    a.write(&data[at..end]);
                    b.write(&data[at..end]);
                    at = end;
                }
                assert_eq!(a.finish_32(), short);
                assert_eq!(b.finish(), long);
                writeln!(out, "{seed} {pattern} {from} {len} 1 {short} {long}").unwrap();
            }
        }
    }
    let block = bytes::bytes(4, 0, (1 << 22) + 1);
    let mut a = XxHash32::with_seed(17);
    let mut b = XxHash64::with_seed(17);
    for _ in 0..1024 {
        a.write(&block);
        b.write(&block);
    }
    writeln!(out, "17 4 0 {} 1024 {} {}", block.len(), a.finish_32(), b.finish()).unwrap();
    out.flush().unwrap();
}
