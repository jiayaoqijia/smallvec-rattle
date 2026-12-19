---
name: smallvec-rattle
description: "Use smallvec-rattle, a proved `SmallVec<T, N>` for Rattle that keeps up to N elements in place and goes to the heap only for more. Use when Rattle code (.rt files) builds many short lists, when allocations of small `Vec`s show up in a profile, when porting Rust code that uses the `smallvec` crate, or when a proof has to say what a `SmallVec` holds."
license: GPL-3.0-only
---

# smallvec-rattle

A vector with room for `N` elements in the value itself. Its contracts are proved, and are those of a `Vec`.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `smallvec-rattle`. If there is none, clone `https://github.com/jiayaoqijia/smallvec-rattle.git` beside the
   project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "smallvec_rattle")
   local_path_override(module_name = "smallvec_rattle", path = "../smallvec-rattle")
   ```

3. Add `"@smallvec_rattle//smallvec"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use smallvec::SmallVec;
use smallvec::smallvec;

let mut v: SmallVec<u32, 8> = smallvec![1, 2, 3];   // not SmallVec<[u32; 8]>
v.push(4);
assert!(!v.spilled());                               // still in place
v.extend([5, 6, 7, 8, 9]);                           // now on the heap
for x in &v { }
let plain: Vec<u32> = v.into_vec();
```

It has the methods of `Vec` that the Rust crate has, such as `pop`, `insert`, `remove`, `swap_remove`, `truncate`, `drain`,
`retain`, `dedup`, `split_off`, `append`, `resize` and `extend_from_slice`, and it's a slice wherever one is wanted.
`insert`, `remove`, `swap_remove`, `split_off` and `drain` panic for an index or a range that doesn't fit. `drain` takes
the range out at once, and not when its iterator is dropped. Missing are `insert_many`, `retain_mut`, `dedup_by`,
`resize_with`, `reserve_exact`, `try_reserve` and `into_boxed_slice`.

Compare one with another `SmallVec`, as in `v == smallvec![1, 2]`, because `==` doesn't take an array.

Choose `N` so that most lists fit. A large `N` makes each move of the value copy more. To go through a long list by value,
call `into_vec()` first, because this crate's `into_iter` is slower than `Vec`'s.

## Prove with it

A contract sees a `SmallVec<T, N>` as `List T`, exactly as it sees a `Vec<T>`. Where the elements are doesn't show. So a
proof about a `Vec` mostly works unchanged after the type is replaced: `push` gives `self.new ≡ self.old ++ [ value ]`, and
`as_slice` a slice that `≡ self.now`.

```rattle
pub fn below(items: &[u32], limit: u32) -> SmallVec<u32, 8>
    ensures { result ≡ specs.below limit items.now }
{
    let mut kept = SmallVec::new();
    for &x in items {
        if x < limit { kept.push(x); }
    }
    kept
}
```

The loop's invariant, in `proofs/Invariants.antt`, says that what was kept and what will be kept make the answer:

```antt
abbrev pub below {𝓁} : below-given {𝓁, _}
below = record {
  loop-x = λ now. now.kept ++ items_below now.limit now.x-iterator ≡ items_below now.limit now.items.now;
}
```

`append-nil` and `append_assoc` in the rule set `default_tactic` then prove the rest. The example has all of its files.
`spilled()` promises only that more than `N` elements are on the heap, so don't state more than that.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
