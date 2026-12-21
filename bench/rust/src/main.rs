// Copyright 2026 The twox-hash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times {
    use std::hash::Hasher;
    include!("../../src/times.rs");
}

fn main() {
    times::all();
}
