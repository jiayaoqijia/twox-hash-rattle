// Copyright 2026 The twox-hash-rattle Authors
// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Both benchmark drivers compile this file.
use twox_hash::{XxHash32, XxHash64};
use std::hint::black_box;
use std::time::Instant;

pub fn numbers(count: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut state: u64 = 20261221;
    for _ in 0..count {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push((state >> 56) as u8);
    }
    out
}

pub fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn compare(len: usize, rounds: usize, streaming: bool) {
    let data = numbers(len);
    let mut short = u64::MAX;
    let mut long = u64::MAX;
    let mut sum: u64 = 0;
    let seed: u32 = black_box(7);
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            let input = black_box(&data);
            let value = if streaming {
                let mut h = XxHash32::with_seed(seed);
                for i in 0..64 {
                    h.write(&input[13 * i..13 * i + 13]);
                }
                h.finish()
            } else {
                XxHash32::oneshot(seed, input) as u64
            };
            sum = sum.wrapping_add(value);
        }
        short = short.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            let input = black_box(&data);
            let value = if streaming {
                let mut h = XxHash64::with_seed(seed as u64);
                for i in 0..64 {
                    h.write(&input[13 * i..13 * i + 13]);
                }
                h.finish()
            } else {
                XxHash64::oneshot(seed as u64, input) as u64
            };
            sum = sum.wrapping_add(value);
        }
        long = long.min(start.elapsed().as_nanos() as u64);
    }
    black_box(sum);
    if streaming {
        println!("64 writes of 13 bytes each");
    } else {
        println!("{} bytes", len);
    }
    line("  XXH32", short, rounds as u64);
    line("  XXH64", long, rounds as u64);
}

pub fn all() {
    compare(4, 2000000, false);
    compare(15, 1000000, false);
    compare(32, 1000000, false);
    compare(1024, 50000, false);
    compare(1 << 20, 40, false);
    compare(13 * 64, 20000, true);
}
