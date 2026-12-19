// Copyright 2026 The smallvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on a `SmallVec`, with what the Rust crate's vector has after each call.
//
// A line is `CALL A B ITEMS = ANSWER SPILLED CONTENTS`. Lists are numbers with commas between them, and `-`
// is an empty list or no answer. `new N` starts a run with a vector that keeps N elements in place, where N
// is 0, 1, 4 or 8.

use smallvec::SmallVec;
use std::fmt::Write;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    // Few different values, so that some are equal.
    fn items(&mut self, most: usize) -> Vec<u32> {
        let count = self.below(most + 1);
        (0..count).map(|_| self.below(6) as u32).collect()
    }
}

fn shown(items: &[u32]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = items.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

fn run<const N: usize>(random: &mut Random, calls: usize, out: &mut String) {
    let mut v: SmallVec<[u32; N]> = SmallVec::new();
    writeln!(out, "new {N} 0 - = - 0 -").unwrap();
    for _ in 0..calls {
        let len = v.len();
        let (mut a, mut b) = (0, 0);
        let mut items: Vec<u32> = Vec::new();
        let mut answer: Vec<u32> = Vec::new();
        let name = match random.below(27) {
            0..=4 => {
                a = random.below(6);
                v.push(a as u32);
                "push"
            }
            5 | 6 => {
                answer.extend(v.pop());
                "pop"
            }
            7 | 8 => {
                (a, b) = (random.below(len + 1), random.below(6));
                v.insert(a, b as u32);
                "insert"
            }
            9 if len > 0 => {
                a = random.below(len);
                answer.push(v.remove(a));
                "remove"
            }
            10 if len > 0 => {
                a = random.below(len);
                answer.push(v.swap_remove(a));
                "swap_remove"
            }
            11 => {
                a = random.below(len + 3);
                v.truncate(a);
                "truncate"
            }
            12 => {
                items = random.items(5);
                v.extend_from_slice(&items);
                "extend_from_slice"
            }
            13 => {
                a = random.below(len + 1);
                items = random.items(4);
                v.insert_from_slice(a, &items);
                "insert_from_slice"
            }
            14 => {
                (a, b) = (random.below(12), random.below(6));
                v.resize(a, b as u32);
                "resize"
            }
            15 => {
                a = random.below(6);
                v.retain(|x| *x as usize != a);
                "retain"
            }
            16 => {
                v.dedup();
                "dedup"
            }
            17 => {
                a = random.below(10);
                v.reserve(a);
                "reserve"
            }
            18 => {
                v.shrink_to_fit();
                "shrink_to_fit"
            }
            19 => {
                items = random.items(6);
                let mut other: SmallVec<[u32; 4]> = SmallVec::from_slice(&items);
                v.append(&mut other);
                assert!(other.is_empty());
                "append"
            }
            20 => {
                a = random.below(len + 1);
                b = a + random.below(len - a + 1);
                answer.extend(v.drain(a..b));
                "drain"
            }
            21 => {
                items = random.items(6);
                v.extend(items.iter().copied());
                "extend"
            }
            22 => {
                answer.extend(v.clone().into_iter().rev());
                "into_iter_rev"
            }
            23 => {
                answer = v.clone().into_vec();
                "into_vec"
            }
            24 => {
                if let Ok(array) = v.clone().into_inner() {
                    answer.extend(array);
                }
                "into_inner"
            }
            25 => {
                items = random.items(9);
                v = SmallVec::from_vec(items.clone().into_boxed_slice().into_vec());
                "from_vec"
            }
            _ => {
                (a, b) = (random.below(6), random.below(10));
                v = SmallVec::from_elem(a as u32, b);
                "from_elem"
            }
        };
        writeln!(
            out,
            "{name} {a} {b} {} = {} {} {}",
            shown(&items),
            shown(&answer),
            v.spilled() as u8,
            shown(&v)
        )
        .unwrap();
    }
}

fn main() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    let mut out = String::new();
    for _ in 0..1500 {
        run::<0>(&mut random, 40, &mut out);
        run::<1>(&mut random, 40, &mut out);
        run::<4>(&mut random, 40, &mut out);
        run::<8>(&mut random, 40, &mut out);
    }
    print!("{out}");
}
