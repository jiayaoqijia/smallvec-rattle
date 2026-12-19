# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `smallvec`

Copyright (c) 2018 The Servo Project Developers, under the [MIT](licenses/smallvec/LICENSE-MIT) or
[Apache-2.0](licenses/smallvec/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `smallvec/src` | The interface of version 1.16.7, in its `src/lib.rs`: the names, the signatures and what each method does |

The code inside is new. The crate uses raw memory, and this one Rattle's `Slot`, where the proof follows whether
a slot is full.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Rattle's library

Copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE).

| Files | Come from |
|:--|:--|
| Parts of `Runs.antt`, `Invariants.antt`, `Filling.antt` and `Picking.antt` in `smallvec/proofs` | The proofs of `VecDeque` and of slices, with other names. A comment marks each part |

## Another `SmallVec` in Rattle

Rattle's compiler [has its own](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/base/src/small_vec.rt),
for elements that are `Copy`. Nothing here comes from it.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
