// Copyright 2026 The smallvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a vector with room for eight numbers in place. This file also compiles against the Rust crate
// `smallvec`, with which it compares: see README.md.

use crate::Small;
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, size: usize, rounds: usize, start: Instant) {
    let nanos = start.elapsed().as_nanos() as u64;
    let tenths = nanos * 10 / rounds as u64;
    println!("{:<30} {:>5} elements {:>7}.{} ns", name, size, tenths / 10, tenths % 10);
}

pub fn all() {
    for size in [4, 8, 64, 1000] {
        let mut items: Vec<u32> = Vec::new();
        for i in 0..size {
            items.push((i * 7 % 13) as u32);
        }
        let rounds = 200000000 / (size + 20);
        // Rattle checks a `+` here and a Rust release build doesn't, so the loops add without a check.
        let mut sum: usize = 0;

        let start = Instant::now();
        for _ in 0..rounds {
            let mut v: Small = Small::new();
            for &x in black_box(&items) {
                v.push(x);
            }
            sum += black_box(&v).len();
        }
        report("push each", size, rounds, start);

        let start = Instant::now();
        for _ in 0..rounds {
            let v: Small = Small::from_slice(black_box(&items));
            sum += black_box(&v).len();
        }
        report("from_slice", size, rounds, start);

        let start = Instant::now();
        for _ in 0..rounds {
            let v: Small = Small::from_slice(black_box(&items));
            for x in v {
                sum = sum.wrapping_add(x as usize);
            }
        }
        report("from_slice, into_iter", size, rounds, start);

        let start = Instant::now();
        for _ in 0..rounds {
            let v: Small = Small::from_slice(black_box(&items));
            for x in v.into_vec() {
                sum = sum.wrapping_add(x as usize);
            }
        }
        report("from_slice, into_vec, iterate", size, rounds, start);

        let mut v: Small = Small::from_slice(&items);
        let start = Instant::now();
        for _ in 0..rounds {
            let x = v.remove(black_box(0));
            v.insert(black_box(size / 2), x);
        }
        sum += v.len();
        report("remove, insert", size, rounds, start);

        let start = Instant::now();
        for _ in 0..rounds {
            let mut v: Small = Small::from_slice(black_box(&items));
            v.retain(|x| *x % 2 == 0);
            sum += black_box(&v).len();
        }
        report("from_slice, retain", size, rounds, start);

        let start = Instant::now();
        for _ in 0..rounds {
            let mut v: Small = Small::from_slice(black_box(&items));
            for x in v.drain(1..size / 2) {
                sum = sum.wrapping_add(x as usize);
            }
            sum += black_box(&v).len();
        }
        report("from_slice, drain", size, rounds, start);
        black_box(sum);
    }
}
