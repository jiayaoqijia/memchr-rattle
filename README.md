<h1 align="center">memchr-rattle</h1>

<p align="center">
  <strong>Fast searches for bytes and substrings, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/BurntSushi/memchr"><code>memchr</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tests-301%2C914%20cases-blue" alt="tests: 301,914 cases" /></a>
  <img src="https://img.shields.io/badge/SIMD-AVX2-blue" alt="SIMD: AVX2" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/BurntSushi/memchr"><img src="https://img.shields.io/badge/port%20of-memchr-dea584?logo=rust&amp;logoColor=white" alt="port of: memchr" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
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

`memchr` finds a byte in a text, and `memmem` a substring. Parsers, text editors and tools like grep spend much of
their time in such searches, so this code looks at 32 bytes at a time with AVX2. The proof shows that it still finds
what the simplest search would, one byte after the other.

```rust
use memchr::memchr;
use memchr::memmem;

let text = b"the quick brown fox";
assert!(memchr(b'k', text) == Some(8));
assert!(memmem::find(text, b"brown") == Some(10));
```

| Claim | Basis |
|:--|:--|
| Each search finds the first place or the last, and never reads outside the text | **Proved**, for every input |
| The results are those of Python and of the Rust crate, in 301,914 cases | **Tested** |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

## Features

- **Proved for every text and needle**: the result is exactly the first place or the last, and `None` only if there is
  none.
- **Vector code, plain specification**: what a search finds takes [60 lines](memchr/specs/Search.antt) to define, with
  no mention of vectors.
- **It never reads outside the text**, not even where the groups of 32 bytes overlap at the ends.
- **It never panics**, and every call ends.
- **As fast as the Rust crate or faster** in most [benchmarks](#benchmarks), with one [known slow case](#what-is-missing).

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
git clone https://github.com/jiayaoqijia/memchr-rattle.git
cd memchr-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write test cases with Python and with the Rust crate, and check them with the proved program
python3 tests/make_vectors.py
(cd tests/oracle && cargo run --release > ../vectors/crate.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/random.txt $PWD/tests/vectors/crate.txt
```

The first build also checks the proofs of Rattle's standard library, and took 29 minutes on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "memchr_rattle")
local_path_override(module_name = "memchr_rattle", path = "../memchr-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@memchr_rattle//memchr",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails.
[`memchr/specs/Search.antt`](memchr/specs/Search.antt) defines what a search finds, going through the text one byte at a
time.

```mermaid
flowchart LR
    src["<b>memchr/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>memchr/specs</b><br/>what a search finds"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>memchr/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `memchr`, `memchr2`, `memchr3` | The place of the first byte that is the needle, or one of the two or three. `None` only if there is none. |
| `memrchr`, `memrchr2`, `memrchr3` | The same for the last one. |
| `memmem::find` | The first place where the needle stands. An empty needle is found at 0. |
| `memmem::rfind` | The last one. An empty needle is found at the text's end. |

Nothing panics, overflows or reads outside a slice, and every call ends. There is one `unsafe` function, which loads 32
bytes of a slice into a vector. The build asks for a proof that they lie inside the slice.

[`memchr/specs/Lemmas.antt`](memchr/specs/Lemmas.antt) has laws for callers, so that your own proofs can use a result:
its place is inside the text, the needle is there, and it isn't anywhere before.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`memchr/src`](memchr/src) and the 60 lines of [`memchr/specs/Search.antt`](memchr/specs/Search.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left.

## Design

A search for a byte compares 32 bytes at a time, and 128 in its main loop. The last group may overlap the one before
it, so there is no slow loop for the bytes that are left.

```mermaid
flowchart LR
    text["text of 32 bytes<br/>or more"] --> a["the first 32"]
    a -- "no hit" --> b["128 at a time"]
    b -- "a hit, or less<br/>than 128 left" --> c["32 at a time"]
    c -- "no hit, less<br/>than 32 left" --> d["the last 32<br/>of the text"]
    a -- "hit" --> found(["its place"])
    c -- "hit" --> found
    d -- "hit" --> found
    d -- "no hit" --> none(["None"])
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class found good
```

A search for a substring first picks two bytes of the needle that are rare in most texts. It tests both at 32 places at
once, and compares the whole needle only where both fit.

## API

| Module | Functions |
|:--|:--|
| `memchr` | `memchr`, `memchr2`, `memchr3`, `memrchr`, `memrchr2`, `memrchr3` |
| `memchr::memmem` | `find`, `rfind` |

### What is missing

- Iterators over all matches, a `Finder` that is built once for many searches, and `memchr_iter().count()`.
- Support for processors without AVX2 (x86-64-v3), which all Rattle programs need. The Rust crate checks for AVX2 when
  it runs, and works without it.
- **A linear worst case for `memmem`.** It tests two rare bytes of the needle at 32 places at once, and then compares.
  For a text of many `a`s and a needle of many `a`s and one `b`, its time grows with the product of the two lengths.
  The Rust crate's stays linear. Don't search for needles that an attacker can choose.

## Use it with an AI model

[`skills/memchr-rattle`](skills/memchr-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each search promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/memchr-rattle
/plugin install memchr-rattle@memchr-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/memchr-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Split this log into lines with memchr, and prove that no line has a line break.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`memchr/src`](memchr/src) | The code, with its contracts |
| [`memchr/specs`](memchr/specs) | What a search finds |
| [`memchr/proofs`](memchr/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that checks them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program passes 301,914 cases: 52,260 with answers from Python's `find` and `rfind`, and 249,654 with answers
from the Rust crate 2.8.4, whose own test cases are among them. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- the search skips 33 places instead of 32
- two groups overlap by 31 places
- `memchr3` ignores its third byte
- the last match is off by one
- a load reads past the end
- the substring search stops too early
- the wrong match is ruled out
- an empty needle is found at 1

</details>

## Benchmarks

Nanoseconds for one search of a text that doesn't have the needle, and the lower the better. `Rust` is `memchr` 2.8.4,
compiled by rustc 1.75 with LTO.

| Bytes of text | `memchr` | Rust | `memrchr` | Rust | `memchr3` | Rust | `memmem::find` | Rust |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 12 | **3.4** | 9.7 | **5.2** | 11.5 | **4.5** | 16.0 | 21.3 | **17.7** |
| 60 | **2.8** | 8.6 | **3.4** | 10.7 | **4.9** | 11.3 | **16.2** | 90.8 |
| 250 | **6.0** | 10.5 | **5.8** | 13.3 | **10.5** | 17.2 | **25.1** | 71.5 |
| 1,000 | **15.6** | 19.1 | **15.8** | 20.7 | **31.1** | 43.1 | **66.9** | 100.6 |
| 16,000 | 211.9 | **164.1** | **201.9** | 202.7 | **437.9** | 584.4 | 1,103.1 | **694.9** |
| 1,000,000 | **20,382** | 20,558 | **20,506** | 21,869 | **34,486** | 37,646 | 77,833 | **75,018** |

These are the better of two runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
Short texts gain from having no check of the processor. At 16,000 bytes, where the cache feeds the loop at full speed,
the Rust crate's `memchr` and `memmem::find` are faster. `bazel run //bench` and `cargo run --release` in `bench/rust`
time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Does the proof cover the AVX2 code?

Yes. The contracts are on the functions that use it, and Rattle has a model of the instructions. That model is one of
the things that the proof rests on.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //memchr:memchr.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/memchr-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

memchr-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface follows [`memchr`](https://github.com/BurntSushi/memchr), copyright (c) 2015 Andrew Gallant, and the cases
in `tests/oracle` come from its tests. It is under the [MIT license](licenses/memchr/LICENSE-MIT) or the
[Unlicense](licenses/memchr/UNLICENSE). Its author has no part in this port.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
