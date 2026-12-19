# smallvec-rattle

A vector in [Rattle](https://github.com/anthropics/rattle) that keeps a few elements in place and uses the
heap only when it has more, with the methods of the Rust crate
[`smallvec`](https://github.com/servo/rust-smallvec).

```rust
let mut v: SmallVec<u32, 8> = smallvec![1, 2, 3];
v.push(4);                  // still in place
v.extend([5, 6, 7, 8, 9]);  // now on the heap
```

**Status: proved.** `bazel build` checks the proofs of every contract below, and it passes with Rattle
`3237c1496` on x86-64 Linux. There is no `unsafe`, no axiom and no unproved function in this repository. The
proof rests on Rattle itself, on its standard library and on the contracts.

## What the contracts say

A contract sees a `SmallVec` as the list of its elements, just as it sees a `Vec`. Where they are doesn't
matter to it. [`smallvec/src/lib.rt`](smallvec/src/lib.rt) promises, for every `T` and `N`:

- what each method gives and leaves. For example, `insert` leaves
  `take index self.old ++ (value ∷ drop index self.old)`.
- when it may panic. `insert`, `remove`, `swap_remove`, `split_off` and `drain` do so only for an index or a
  range that doesn't fit. Cloning methods may also panic if a `clone` does. `push` and `pop` never do, unless
  a method of `T` does.
- that `truncate`, `clear` and the destructors drop each element that goes, so none leaks.
- that `==`, `<` and `hash` agree with those of a slice.
- that nothing reads a slot without a value, writes outside its memory or drops a value twice, and that every
  call ends if the methods of `T` do. `Debug`, and adding from an iterator that may not end, are left out of
  that.

Five advisories report memory errors in old versions of the Rust crate:
[2018-0003](https://rustsec.org/advisories/RUSTSEC-2018-0003.html),
[2018-0018](https://rustsec.org/advisories/RUSTSEC-2018-0018.html),
[2019-0009](https://rustsec.org/advisories/RUSTSEC-2019-0009.html),
[2019-0012](https://rustsec.org/advisories/RUSTSEC-2019-0012.html) and
[2021-0003](https://rustsec.org/advisories/RUSTSEC-2021-0003.html). All are fixed there. Here, the build
refuses code with such an error.

## What it doesn't do

- The type is `SmallVec<T, N>` and not `SmallVec<[T; N]>`.
- `drain` takes the range out at once, and not when its iterator is dropped.
- `insert_many`, `retain_mut`, `dedup_by`, `resize_with`, `reserve_exact`, `try_reserve`, `into_boxed_slice`,
  the functions on raw parts and the crate's optional features are missing.
- A contract says that the capacity is enough for the elements, and that more than `N` are on the heap. How
  much memory it takes, and when it moves there, is only tested.
- The program ends if there is no memory left.

## Tests

The proved program replays 246,000 random calls on vectors with room for 0, 1, 4 and 8 elements. After each
it compares the answer, the elements and `spilled()` with those of the Rust crate 1.16.7. It also counts the
drops of `Rc`s.

```sh
bazel build //smallvec //tests/vector_test
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/crate.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/crate.txt
```

Rattle's compiler runs on x86-64 Linux. Set the path of your Rattle checkout in `MODULE.bazel` first.

## Speed

Nanoseconds for a `SmallVec` of `u32` with room for 8, the best of three runs, on a shared cloud machine
(Intel Xeon at 2.2 GHz). `rust` is `smallvec` 1.16.7, compiled by rustc 1.75 with LTO.

| | 4 elements | rust | 8 | rust | 64 | rust | 1,000 | rust |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| `push` each | 10.4 | 10.4 | 17.3 | 16.6 | 167 | 237 | 2,208 | 2,933 |
| `from_slice` | 8.4 | 4.5 | 8.6 | 4.3 | 29.4 | 25.0 | 83.3 | 103 |
| that, and `into_iter` | 14.5 | 11.8 | 20.2 | 14.0 | 167 | 51.0 | 2,007 | 399 |
| that, and `into_vec` before it | 28.5 | 35.8 | 28.1 | 38.9 | 39.5 | 38.4 | 155 | 303 |
| `from_slice`, `retain` | 13.6 | 7.2 | 16.9 | 10.2 | 81.0 | 69.3 | 817 | 821 |
| `from_slice`, `drain(1..len / 2)` | 23.0 | 12.4 | 30.4 | 11.7 | 106 | 44.7 | 1,249 | 242 |
| `remove` the first, `insert` it | 8.8 | 10.3 | 12.4 | 13.0 | 16.2 | 17.4 | 96.4 | 93.6 |

The Rust crate is faster at `drain`, at copying a few elements, and most of all at moving elements out with
`into_iter`. There the compiler doesn't find a fast loop for this crate. For a long vector, call `into_vec()`
first. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## Licence

MIT or Apache-2.0, as you prefer, but for some lemmas and proofs that come from Rattle's own library. Those
are under the Apache License 2.0, and a comment in `smallvec/proofs` marks each.
