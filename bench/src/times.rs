// Copyright 2026 The num-integer-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the main functions over 1,024 numbers. This file also compiles against the Rust crate `num-integer`, with
// which it compares: see README.md.

use num_integer::{Average, Integer, Roots};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 7;
const COUNT: usize = 1024;

// The best of the runs, each over all the numbers `rounds` times, in hundredths of a nanosecond for one call.
fn time(name: &str, rounds: usize, mut f: impl FnMut(usize) -> u64) {
    let mut best = u128::MAX;
    let mut sink: u64 = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            for i in 0..COUNT {
                sink = sink.wrapping_add(f(i));
            }
        }
        let took = start.elapsed().as_nanos();
        if took < best {
            best = took;
        }
    }
    black_box(sink);
    let hundredths = best * 100 / (rounds * COUNT) as u128;
    println!("{:<28} {:>7}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn numbers() -> (Vec<u64>, Vec<u64>) {
    let mut state: u64 = 1;
    let mut a = Vec::new();
    let mut b = Vec::new();
    for _ in 0..COUNT {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a.push(state >> 1);
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        b.push((state >> 20) | 1);
    }
    (a, b)
}

pub fn all() {
    let (a, b) = numbers();
    let mut wide: Vec<u128> = Vec::new();
    let mut signed: Vec<i64> = Vec::new();
    let mut divisors: Vec<i64> = Vec::new();
    for i in 0..COUNT {
        wide.push((a[i] as u128) * (a[i] as u128 + 7));
        signed.push((a[i] as i64).wrapping_sub(1 << 62));
        divisors.push((((b[i] % 2000) as i64) - 1000) | 1);
    }
    time("gcd u64", 20, |i| Integer::gcd(black_box(&a[i]), black_box(&b[i])));
    time("gcd u128", 10, |i| Integer::gcd(black_box(&wide[i]), black_box(&(b[i] as u128))) as u64);
    time("lcm u32", 20, |i| Integer::lcm(black_box(&((a[i] as u32) >> 16)), black_box(&((b[i] as u32) >> 16))) as u64);
    time("div_floor i64", 200, |i| Integer::div_floor(black_box(&signed[i]), black_box(&divisors[i])) as u64);
    time("mod_floor i64", 200, |i| Integer::mod_floor(black_box(&signed[i]), black_box(&divisors[i])) as u64);
    time("div_ceil i64", 200, |i| Integer::div_ceil(black_box(&signed[i]), black_box(&divisors[i])) as u64);
    time("sqrt u64", 50, |i| Roots::sqrt(black_box(&a[i])));
    time("cbrt u64", 50, |i| Roots::cbrt(black_box(&a[i])));
    time("nth_root u64, 5", 50, |i| Roots::nth_root(black_box(&a[i]), 5));
    time("average_floor u64", 200, |i| Average::average_floor(black_box(&a[i]), black_box(&b[i])));
}
