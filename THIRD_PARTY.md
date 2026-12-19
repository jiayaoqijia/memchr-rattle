# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `memchr`

Copyright (c) 2015 Andrew Gallant, under the [MIT license](licenses/memchr/LICENSE-MIT) or the
[Unlicense](licenses/memchr/UNLICENSE), as you choose.

| Files | Follow |
|:--|:--|
| `memchr/src` | The interface of version 2.8.4, and the idea of its searches: groups that overlap at the end, and two rare bytes for a substring |
| `tests/oracle` | The cases of its own tests |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Other searches in Rattle

[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/memchr) has a `memchr` and a `memmem` with proofs, and
Rattle's own library [finds a byte in a slice](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/slice/words.rt).
Nothing here comes from them.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
