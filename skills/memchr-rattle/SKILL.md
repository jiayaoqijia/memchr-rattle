---
name: memchr-rattle
description: "Use memchr-rattle, proved AVX2 searches for bytes and substrings in Rattle. Use when Rattle code (.rt files) looks for a byte, a delimiter, a line break or a substring in bytes or text, when a parser or a byte loop is slow, when porting Rust code that uses the `memchr` crate or `memmem`, or when a proof has to say that a search found the first or the last place."
license: GPL-3.0-only
---

# memchr-rattle

Searches that look at 32 bytes at a time, and are proved to find what the simplest loop would.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `memchr-rattle`. If there is none, clone `https://github.com/jiayaoqijia/memchr-rattle.git` beside the
   project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "memchr_rattle")
   local_path_override(module_name = "memchr_rattle", path = "../memchr-rattle")
   ```

3. Add `"@memchr_rattle//memchr"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use memchr::{memchr, memchr2, memchr3, memrchr};
use memchr::memmem;

let first = memchr(b'\n', text);                  // Option<usize>
let quote_or_backslash = memchr2(b'"', b'\\', text);
let last = memrchr(b'/', path);
let at = memmem::find(text, b"needle");           // the text first, then the needle
let at_end = memmem::rfind(text, b"needle");
```

`memrchr2` and `memrchr3` exist too. The byte functions take the needle first, and `memmem` takes the text first. An empty
needle is found at 0 by `find` and at the end by `rfind`. Nothing panics. To find every match, search again in the part
after the last one, since there are no iterators and no `Finder`.

**Don't let an attacker choose a `memmem` needle for long texts.** The worst case takes time in proportion to the product
of the two lengths, as for a text of many `a`s and a needle of many `a`s and one `b`.

## Prove with it

The results are equal to plain functions over lists in `Rattle.memchr.specs`:

| Call | Fact |
|:--|:--|
| `memchr(b, text)` | `result ≡ first (is b) text.now` |
| `memchr2(a, b, text)`, `memchr3(a, b, c, text)` | `first (is_either a b)`, `first (is_any a b c)` |
| `memrchr` and its variants | The same with `last` |
| `memmem::find(text, needle)`, `rfind` | `result ≡ find needle.now text.now`, with the needle first, and `rfind` |

`Rattle.memchr.specs.Lemmas` says what that means for a place. The default tactic doesn't know these, so name them:

| Lemma | Says |
|:--|:--|
| `first-some hit bytes place is` | If `first hit bytes ≡ some place`: the place is inside, it's a hit, and no place before it is (`.0`, `.1`, `.2`) |
| `first-none hit bytes is` | If it's `none`: no place is a hit |
| `last-some`, `last-none` | The same for `last`, with no hit after the place |
| `find-some`, `find-none`, `rfind-some`, `rfind-none` | The same for a needle |

`is_hit hit bytes i` in them is `hit (get_or bytes i 0)`, and `is_at needle text i` is `starts_with needle (drop i text)`.

Even a slice up to the place that was found needs the first one, to prove that the place is inside:

```antt
pub first_line-split_at-requires {𝓁} : first_line-split_at-requires-goal {𝓁}
first_line-split_at-requires known =
    let found = first-some (is 10) known.args.text.now known.in-Some.field-0 (sym known.memchr.ensures.value ∙ known.in-Some.is) in
    omega only (found.0)
```

The example goes on to prove that `first_line` returns a line without a line break.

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
