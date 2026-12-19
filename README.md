<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">smallvec-rattle</h1>

<p align="center">
  <strong>A vector that keeps a few elements in place, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/servo/rust-smallvec"><code>smallvec</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20smallvec%201.16.7-246%2C000%20calls-blue" alt="tested against smallvec 1.16.7: 246,000 calls" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/servo/rust-smallvec"><img src="https://img.shields.io/badge/port%20of-smallvec-dea584?logo=rust&amp;logoColor=white" alt="port of: smallvec" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

A `SmallVec<T, N>` is a vector with room for `N` elements in the value itself. It uses the heap only when it has more,
so short lists need no allocation.

```rust
use smallvec::{SmallVec, smallvec};

let mut v: SmallVec<u32, 8> = smallvec![1, 2, 3];
v.push(4);
assert!(!v.spilled());        // still in place
v.extend([5, 6, 7, 8, 9]);
assert!(v.spilled());         // now on the heap
```

| Claim | Basis |
|:--|:--|
| Each method does what its contract says, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It behaves as the Rust crate does, on 246,000 random calls | **Tested** |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

**Related work.** Rattle's own compiler has
[a `SmallVec` with proofs](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/base/src/small_vec.rt),
for elements that are `Copy`. This one takes elements of any type, and has the interface of the Rust crate.

## Features

- **Proved for every `T` and `N`**: each method does to the list of elements what its contract says.
- **No `unsafe`**: no slot without a value is read, and no value is dropped twice or lost.
- **Five memory bugs ruled out**: those that [advisories](#bugs-that-cant-happen-here) report in old versions of the Rust crate.
- **A contract like that of `Vec`**: your proofs needn't care where the elements are.
- **The methods of the Rust crate**, without [a few of them](#what-is-missing).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/smallvec-rattle.git
cd smallvec-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/crate.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/crate.txt
```

The first build also checks the proofs of Rattle's standard library, and took 29 minutes on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "smallvec_rattle")
local_path_override(module_name = "smallvec_rattle", path = "../smallvec-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@smallvec_rattle//smallvec",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `SmallVec` as
the list of its elements, just as it sees a `Vec`. Where they are doesn't matter to it.

```mermaid
flowchart LR
    src["<b>smallvec/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>smallvec/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>smallvec/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

- **What each method gives and leaves.** For example, `insert` leaves `take index self.old ++ (value ∷ drop index self.old)`.
- **When it may panic.** `insert`, `remove`, `swap_remove`, `split_off` and `drain` do so only for an index or a range
  that doesn't fit. Methods that clone may also panic if a `clone` does. `push` and `pop` never do, unless a method of
  `T` does.
- **No leaks.** `truncate`, `clear` and the destructors drop each element that goes.
- **Agreement with slices.** `==`, `<` and `hash` give what they give for a slice.
- **Memory safety.** Nothing reads a slot without a value, writes outside its memory or drops a value twice.
- **Every call ends**, if the methods of `T` do. `Debug`, and adding from an iterator that may not end, are left out of
  that.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`smallvec/src`](smallvec/src), which use the words of Rattle's own `Vec`.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. A contract says
that the capacity is enough for the elements, and that more than `N` are on the heap. When they move there is only
tested.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

### Bugs that can't happen here

Five advisories report memory errors in old versions of the Rust crate. All are fixed there. Here, the build refuses
code with such an error.

| Advisory | What went wrong |
|:--|:--|
| [RUSTSEC-2018-0003](https://rustsec.org/advisories/RUSTSEC-2018-0003.html) | `insert_many` could drop a value twice if the iterator panicked |
| [RUSTSEC-2018-0018](https://rustsec.org/advisories/RUSTSEC-2018-0018.html) | Values of any type were created without being initialised |
| [RUSTSEC-2019-0009](https://rustsec.org/advisories/RUSTSEC-2019-0009.html) | `grow` to the present capacity freed the elements, and they stayed in use |
| [RUSTSEC-2019-0012](https://rustsec.org/advisories/RUSTSEC-2019-0012.html) | `grow` to less than the capacity corrupted the allocator's data |
| [RUSTSEC-2021-0003](https://rustsec.org/advisories/RUSTSEC-2021-0003.html) | `insert_many` wrote past the end of its buffer |

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 851 | 195 | 1,490 |

That is less than two lines of proof for each line of code. Most of them are about the slots inside the value: which of
them have an element, and that each element is moved or dropped once. A reader can skip them, since the build checks
them. The contracts have to be read.

## Design

A `SmallVec` is in one of two states. Either its elements are in `N` slots inside the value, with a count of the full
ones, or they are in a `Vec`.

```mermaid
stateDiagram-v2
    direction LR
    inline: In place, at most N elements
    heap: On the heap, in a Vec
    [*] --> inline: new, from_buf
    [*] --> heap: with_capacity above N
    inline --> heap: one element too many, or reserve
    heap --> inline: shrink_to_fit, if they fit
```

A vector that has moved to the heap stays there when it gets shorter, as in the Rust crate. The contracts speak only of
the list of elements, so your proofs never see which state it's in.

## API

| Part | Available |
|:--|:--|
| Create | `new`, `with_capacity`, `smallvec!`, `from_buf`, `from_array`, `from_vec`, `from_slice`, `from_elem`, `From`, `FromIterator`, `Default`, `Clone` |
| Size | `len`, `is_empty`, `capacity`, `inline_size`, `spilled`, `reserve`, `shrink_to_fit` |
| Add | `push`, `insert`, `append`, `extend_from_slice`, `insert_from_slice`, `resize`, `Extend` |
| Remove | `pop`, `remove`, `swap_remove`, `truncate`, `clear`, `split_off`, `drain`, `retain`, `dedup` |
| Convert | `as_slice`, `as_mut_slice`, `into_vec`, `into_inner`, `into_iter` |
| Compare and show | `==`, `<`, `Ord`, `Hash`, `Debug`, and all methods of slices |

### What is missing

- The type is `SmallVec<T, N>` and not `SmallVec<[T; N]>`.
- `drain` takes the range out at once, and not when its iterator is dropped.
- `insert_many`, `retain_mut`, `dedup_by`, `resize_with`, `reserve_exact`, `try_reserve`, `into_boxed_slice`, the
  functions on raw parts and the crate's optional features.

## Use it with an AI model

[`skills/smallvec-rattle`](skills/smallvec-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each method
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/smallvec-rattle
/plugin install smallvec-rattle@smallvec-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/smallvec-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Collect the matches in a SmallVec so that short lists don't allocate, and prove that they are in order.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`smallvec/src`](smallvec/src) | The code, with its contracts |
| [`smallvec/specs`](smallvec/specs) | The definitions that the contracts use |
| [`smallvec/proofs`](smallvec/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 246,000 random calls on vectors with room for 0, 1, 4 and 8 elements. After each it
compares the answer, the elements and `spilled()` with those of the Rust crate 1.16.7. It also counts the drops of
`Rc`s. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `insert` writes into an array that is full
- `truncate` leaks an element
- the iterator leaks the elements that are left
- `next_back` gives an element twice
- `split_off` keeps its old length
- `dedup` compares with the wrong element
- `drain` turns the elements by the wrong count
- `resize` adds one too many

</details>

## Benchmarks

Nanoseconds for a `SmallVec` of `u32` with room for 8, and the lower the better. `Rust` is `smallvec` 1.16.7, compiled by
rustc 1.97 with LTO and for a processor with AVX2, which a Rattle program always needs.

| | 4 elements | Rust | 8 | Rust | 64 | Rust | 1,000 | Rust |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| `push` each | **10.3** | 10.8 | **17.4** | 18.5 | **168** | 270 | **2,204** | 3,091 |
| `from_slice` | 8.6 | **5.6** | 8.7 | **5.3** | 29.1 | **25.0** | **84.2** | 102 |
| that, and `into_iter` | 15.3 | **12.9** | 20.3 | **14.9** | 167 | **33.0** | 2,008 | **196** |
| that, and `into_vec` before it | **28.7** | 37.6 | **29.0** | 40.6 | 39.4 | **31.1** | **156** | 198 |
| `from_slice`, `retain` | 13.8 | **9.1** | 16.9 | **11.2** | 81.5 | **73.7** | **823** | 891 |
| `from_slice`, `drain(1..len / 2)` | 23.1 | **11.3** | 31.0 | **11.8** | 107 | **42.2** | 1,250 | **180** |
| `remove` the first, `insert` it | **8.9** | 10.2 | **13.2** | 13.3 | **16.3** | 17.4 | 96.8 | **90.7** |

These are the best of three runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
The Rust crate is faster at `drain`, at copying a few elements, and most of all at moving elements out with
`into_iter`, up to ten times. There the compiler doesn't find a fast loop for this crate. For a long vector, call
`into_vec()` first. `bazel run //bench` and `RUSTFLAGS="-C target-feature=+avx2" cargo run --release` in `bench/rust`
time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //smallvec:smallvec.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/smallvec-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

smallvec-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`smallvec`](https://github.com/servo/rust-smallvec), copyright (c) 2018 The Servo Project
Developers, which is under the [MIT](licenses/smallvec/LICENSE-MIT) or [Apache-2.0](licenses/smallvec/LICENSE-APACHE)
license. Some lemmas and proofs come from Rattle's own library, copyright 2026 Anthropic PBC, under
[Apache-2.0](licenses/rattle/LICENSE), and a comment in `smallvec/proofs` marks each. Their authors have no part in this
port.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
