// Copyright 2026 The twox-hash-rattle Authors
// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Check direct hashes and incremental writes against tests/oracle.
mod bytes;

use twox_hash::{XxHash32, XxHash64};

fn check(seed: u64, input: &[u8], cuts: &[usize], repeats: u64, short: u64, long: u64) -> bool {
    let seed32 = (seed % 0x1_0000_0000) as u32;
    if repeats == 1 {
        if XxHash32::oneshot(seed32, input) as u64 != short || XxHash64::oneshot(seed, input) != long {
            return false;
        }
    }
    let mut a = XxHash32::with_seed(seed32);
    let mut b = XxHash64::with_seed(seed);
    for _ in 0..repeats {
        let mut at = 0;
        for &end in cuts {
            a.write(&input[at..end]);
            b.write(&input[at..end]);
            at = end;
            if repeats == 1 {
                if a.finish_32() != XxHash32::oneshot(seed32, &input[..end])
                    || b.finish() != XxHash64::oneshot(seed, &input[..end]) {
                    return false;
                }
            }
        }
    }
    a.write(&[]);
    b.write(&[]);
    let len = input.len() as u64 * repeats;
    a.seed() == seed32 && b.seed() == seed
        && a.total_len() == len && b.total_len() == len
        && a.total_len_32() as u64 == len % 0x1_0000_0000
        && a.finish() == short && a.finish_32() as u64 == short && b.finish() == long
}

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let (seed, next) = number(&data, from);
        let (pattern, next) = number(&data, next);
        let (random, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let (repeats, next) = number(&data, next);
        let (short, next) = number(&data, next);
        let (long, after) = number(&data, next);
        let input = bytes::bytes(pattern, random, len as usize);
        let cuts = bytes::cuts(random, len as usize);
        if check(seed, &input, &cuts, repeats, short, long) {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong result at byte {}", from);
        }
        from = after;
    }
    // Check every two-way cut through two stripes plus a byte, including empty writes.
    for len in 0..=65 {
        let input = bytes::bytes(2, 1234, len);
        let a = XxHash32::oneshot(7, &input);
        let b = XxHash64::oneshot(7, &input);
        for cut in 0..=len {
            if check(7, &input, &[cut, cut, len], 1, a as u64, b) {
                passed += 1;
            } else {
                failed += 1;
                println!("wrong result at length {} cut {}", len, cut);
            }
        }
    }
    assert!(XxHash32::default().finish_32() == 0x02cc5d05);
    assert!(XxHash64::default().finish() == 0xef46db3751d8e999);
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed != 42552 {
        std::process::exit(1);
    }
}
