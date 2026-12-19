// Copyright 2026 The smallvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares
// what each call gives and leaves with what the Rust crate's vector gave and had.

use smallvec::SmallVec;
use smallvec::smallvec;
use std::rc::Rc;

struct Call<'a> {
    name: &'a [u8],
    a: usize,
    b: usize,
    items: Vec<u32>,
    answer: Vec<u32>,
    spilled: bool,
    left: Vec<u32>,
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<u32> {
    let mut all: Vec<u32> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]) as u32);
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn call_of<'a>(line: &'a [u8]) -> Call<'a> {
    let w = words(line);
    Call {
        name: w[0],
        a: number(w[1]),
        b: number(w[2]),
        items: numbers(w[3]),
        answer: numbers(w[5]),
        spilled: w[6] == b"1",
        left: numbers(w[7]),
    }
}

fn do_call<const N: usize>(v: &mut SmallVec<u32, N>, call: &Call) -> Vec<u32> {
    let mut answer: Vec<u32> = Vec::new();
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new" {
        *v = SmallVec::new();
    } else if name == b"push" {
        v.push(a as u32);
    } else if name == b"pop" {
        if let Some(x) = v.pop() {
            answer.push(x);
        }
    } else if name == b"insert" {
        v.insert(a, b as u32);
    } else if name == b"remove" {
        answer.push(v.remove(a));
    } else if name == b"swap_remove" {
        answer.push(v.swap_remove(a));
    } else if name == b"truncate" {
        v.truncate(a);
    } else if name == b"extend_from_slice" {
        v.extend_from_slice(&call.items);
    } else if name == b"insert_from_slice" {
        v.insert_from_slice(a, &call.items);
    } else if name == b"resize" {
        v.resize(a, b as u32);
    } else if name == b"retain" {
        v.retain(|x: &u32| *x as usize != a);
    } else if name == b"dedup" {
        v.dedup();
    } else if name == b"reserve" {
        v.reserve(a);
    } else if name == b"shrink_to_fit" {
        v.shrink_to_fit();
    } else if name == b"append" {
        let mut other: SmallVec<u32, 4> = SmallVec::from_slice(&call.items);
        v.append(&mut other);
        assert!(other.is_empty());
    } else if name == b"drain" {
        for x in v.drain(a..b) {
            answer.push(x);
        }
    } else if name == b"extend" {
        v.extend(call.items.clone());
    } else if name == b"into_iter_rev" {
        let mut left = v.clone().into_iter();
        while let Some(x) = left.next_back() {
            answer.push(x);
        }
    } else if name == b"into_vec" {
        answer = v.clone().into_vec();
    } else if name == b"into_inner" {
        if let Ok(array) = v.clone().into_inner() {
            for x in array {
                answer.push(x);
            }
        }
    } else if name == b"from_vec" {
        *v = SmallVec::from_vec(call.items.clone());
    } else if name == b"from_elem" {
        *v = SmallVec::from_elem(a as u32, b);
    } else {
        panic!("no such call");
    }
    answer
}

fn passes<const N: usize>(v: &mut SmallVec<u32, N>, call: &Call) -> bool {
    let answer = do_call(v, call);
    let mut seen: Vec<u32> = Vec::new();
    for x in &*v {
        seen.push(*x);
    }
    answer == call.answer
        && v.as_slice() == call.left.as_slice()
        && seen == call.left
        && v.len() == call.left.len()
        && v.capacity() >= v.len()
        && v.capacity() >= N
        && v.spilled() == call.spilled
}

fn replay(data: &[u8]) -> (usize, usize) {
    let mut v0: SmallVec<u32, 0> = SmallVec::new();
    let mut v1: SmallVec<u32, 1> = SmallVec::new();
    let mut v4: SmallVec<u32, 4> = SmallVec::new();
    let mut v8: SmallVec<u32, 8> = SmallVec::new();
    let (mut size, mut passed, mut failed) = (0, 0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let call = call_of(line);
            if call.name == b"new" {
                size = call.a;
            }
            let ok = match size {
                0 => passes(&mut v0, &call),
                1 => passes(&mut v1, &call),
                4 => passes(&mut v4, &call),
                _ => passes(&mut v8, &call),
            };
            if ok {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {}", String::from_utf8_lossy(line));
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed)
}

// Counts the clones of an `Rc` that are alive, so a value that is dropped twice or never shows.
fn counts<const N: usize>() {
    let one = Rc::new(7u32);
    {
        let mut v: SmallVec<Rc<u32>, N> = SmallVec::new();
        for _ in 0..10 {
            v.push(one.clone());
        }
        assert!(Rc::strong_count(&one) == 11);
        v.truncate(8);
        assert!(Rc::strong_count(&one) == 9);
        drop(v.remove(2));
        drop(v.swap_remove(0));
        assert!(Rc::strong_count(&one) == 7);
        v.insert(3, one.clone());
        let copy = v.clone();
        assert!(Rc::strong_count(&one) == 15);
        drop(copy);
        assert!(Rc::strong_count(&one) == 8);

        let mut left = v.drain(1..6);
        assert!(v.len() == 2);
        drop(left.next());
        drop(left.next_back());
        assert!(Rc::strong_count(&one) == 6);
        drop(left);
        assert!(Rc::strong_count(&one) == 3);

        v.resize(5, one.clone());
        v.shrink_to_fit();
        assert!(Rc::strong_count(&one) == 6);
        let mut index = 0;
        v.retain(|_: &Rc<u32>| {
            index += 1;
            index % 2 == 0
        });
        assert!(v.len() == 2);
        assert!(Rc::strong_count(&one) == 3);
        v.dedup();
        assert!(Rc::strong_count(&one) == 2);

        let mut all = v.into_iter();
        assert!(all.next().is_some());
        assert!(all.next().is_none());
    }
    assert!(Rc::strong_count(&one) == 1);
}

fn literals() {
    let a: SmallVec<u32, 4> = smallvec![1, 2, 3];
    let b: SmallVec<u32, 2> = smallvec![1, 2, 3];
    let c: SmallVec<u32, 4> = smallvec![9; 3];
    let d: SmallVec<u32, 4> = smallvec![];
    assert!(a.as_slice() == b.as_slice());
    assert!(!a.spilled() && b.spilled());
    assert!(c.as_slice() == &[9, 9, 9]);
    assert!(d.is_empty());
    let e: SmallVec<u32, 4> = smallvec![1, 2, 4];
    assert!(a < e && a != e && a == a.clone());
    assert!(a[1] == 2);
    let f: SmallVec<u32, 4> = a.iter().map(|x: &u32| *x * 2).collect();
    assert!(f.as_slice() == &[2, 4, 6]);

    // The example in README.md.
    let mut v: SmallVec<u32, 8> = smallvec![1, 2, 3];
    v.push(4);
    assert!(!v.spilled());
    v.extend([5, 6, 7, 8, 9]);
    assert!(v.spilled() && v.as_slice() == &[1, 2, 3, 4, 5, 6, 7, 8, 9]);

    // These two capacities are in the Rust crate's own tests.
    let g: SmallVec<u8, 3> = SmallVec::with_capacity(1);
    assert!(!g.spilled() && g.capacity() == 3);
    let h: SmallVec<u8, 3> = SmallVec::with_capacity(10);
    assert!(h.spilled() && h.capacity() == 10);
}

fn main() {
    counts::<0>();
    counts::<1>();
    counts::<4>();
    counts::<6>();
    counts::<16>();
    literals();

    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("vector_test: {passed} passed, {failed} failed");
    if failed > 0 {
        std::process::exit(1);
    }
}
