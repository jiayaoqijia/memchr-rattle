# memchr-rattle

Fast searches for bytes and substrings in [Rattle](https://github.com/anthropics/rattle), with the
functions of the Rust crate [`memchr`](https://github.com/BurntSushi/memchr): `memchr`, `memchr2`,
`memchr3`, `memrchr`, `memrchr2`, `memrchr3`, `memmem::find` and `memmem::rfind`.

**Status: proved.** `bazel build` checks the proofs of every contract below, and it passes with Rattle
`3237c1496` on x86-64 Linux. There are no axioms and no unproved functions in this repository. The
proof rests on Rattle itself and on the specification.

## What the contracts say

[`memchr/specs/Search.antt`](memchr/specs/Search.antt) says in about 40 lines of definitions what a
search finds. It goes through the text one byte at a time, and knows nothing of vectors. Against it, the
code in [`memchr/src`](memchr/src) promises that:

- each function returns exactly that place, the first or the last, and `None` only if there is none.
- an empty needle is found at 0 by `find`, and at the text's end by `rfind`, as in the Rust crate.
- nothing panics, overflows or reads outside a slice, and every call ends.

The code looks at 32 bytes at a time with AVX2, and at 128 where nothing is found for long. The groups
at the ends overlap, and the proof covers that too.

## What it doesn't do

- It has no iterators, no `Finder` that is built once for many searches, and no `memchr_iter().count()`.
- It needs a processor with AVX2 (x86-64-v3), as all Rattle programs do. The Rust crate checks for AVX2
  when it runs, and works without it.
- `memmem` tests two rare bytes of the needle at 32 places at once, and then compares. In the worst case,
  like many `a`s with a needle of many `a`s and one `b`, its time grows with the product of the two
  lengths. The Rust crate's stays linear.

## Tests

The proved program passes 301,914 cases: 52,260 with answers from Python's `find` and `rfind`, and
249,654 with answers from the Rust crate 2.8.4, whose own test cases are among them.

```sh
bazel build //memchr //tests/vector_test
python3 tests/make_vectors.py
(cd tests/oracle && cargo run --release > ../vectors/crate.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/random.txt $PWD/tests/vectors/crate.txt
```

Rattle's compiler runs on x86-64 Linux. Set the path of your Rattle checkout in `MODULE.bazel` first.

## Speed

Nanoseconds for one search of a text that doesn't have the needle, the better of two runs, on a shared
cloud machine (Intel Xeon at 2.2 GHz). `rust` is `memchr` 2.8.4, compiled by rustc 1.75 with LTO.

| Bytes of text | `memchr` | rust | `memrchr` | rust | `memchr3` | rust | `memmem::find` | rust |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 12 | 3.4 | 9.7 | 5.2 | 11.5 | 4.5 | 16.0 | 21.3 | 17.7 |
| 60 | 2.8 | 8.6 | 3.4 | 10.7 | 4.9 | 11.3 | 16.2 | 90.8 |
| 250 | 6.0 | 10.5 | 5.8 | 13.3 | 10.5 | 17.2 | 25.1 | 71.5 |
| 1,000 | 15.6 | 19.1 | 15.8 | 20.7 | 31.1 | 43.1 | 66.9 | 100.6 |
| 16,000 | 211.9 | 164.1 | 201.9 | 202.7 | 437.9 | 584.4 | 1,103.1 | 694.9 |
| 1,000,000 | 20,382 | 20,558 | 20,506 | 21,869 | 34,486 | 37,646 | 77,833 | 75,018 |

Short texts gain from having no check of the processor. At 16,000 bytes, where the cache feeds the loop
at full speed, the Rust crate's `memchr` and `memmem::find` are faster. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## Licence

MIT or Apache-2.0, as you prefer. The cases in `tests/oracle` come from the tests of the Rust crate,
which is under the MIT license or the Unlicense.
