// Copyright 2026 The memchr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `memchr` 2.8.4.
//!
//! The first cases are those of the crate's own tests (src/tests, under the MIT license or the
//! Unlicense), padded at the front and at the back as those do. The rest are random.

use std::io::Write;

const BYTES: &[(&str, &[u8])] = &[
    ("a", b"a"),
    ("aa", b"a"),
    ("aaa", b"a"),
    ("", b"a"),
    ("z", b"a"),
    ("zz", b"a"),
    ("zza", b"a"),
    ("zaza", b"a"),
    ("zzza", b"a"),
    ("\x00a", b"a"),
    ("\x00", b"\x00"),
    ("\x00\x00", b"\x00"),
    ("\x00a\x00", b"\x00"),
    ("zzzzzzzzzzzzzzzza", b"a"),
    ("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzza", b"a"),
    ("az", b"az"),
    ("az", b"xy"),
    ("az", b"ay"),
    ("az", b"xz"),
    ("yyyyaz", b"az"),
    ("yyyyaz", b"za"),
    ("xyz", b"xyz"),
    ("zxy", b"xyz"),
    ("zxy", b"xaz"),
    ("zxy", b"taz"),
    ("yxz", b"taz"),
];

const TEXTS: &[(&str, &str)] = &[
    ("", ""), ("", "a"), ("", "ab"), ("", "abc"), ("a", ""), ("a", "a"), ("a", "aa"), ("a", "ba"),
    ("a", "bba"), ("a", "bbba"), ("a", "bbbab"), ("a", "bbbabb"), ("a", "bbbabbb"), ("a", "bbbbbb"),
    ("ab", ""), ("ab", "a"), ("ab", "b"), ("ab", "ab"), ("ab", "aab"), ("ab", "aaab"), ("ab", "abaab"),
    ("ab", "baaab"), ("ab", "acb"), ("ab", "abba"), ("abc", "ab"), ("abc", "abc"), ("abc", "abcz"),
    ("abc", "abczz"), ("abc", "zabc"), ("abc", "zzabc"), ("abc", "azbc"), ("abc", "abzc"),
    ("abczdef", "abczdefzzzzzzzzzzzzzzzzzzzz"), ("abczdef", "zzzzzzzzzzzzzzzzzzzzabczdef"),
    ("xyz", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaxyz"), ("\0\x15", "\0\x15\x15\0"), ("\0\x1e", "\x1e\0"),
];

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return ".".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

struct Out(Box<dyn Write>);

impl Out {
    fn put(&mut self, name: &str, needle: &[u8], text: &[u8], place: Option<usize>) {
        let place = place.map_or("-".into(), |i| i.to_string());
        writeln!(self.0, "{name} {} {} {place}", hex(needle), hex(text)).unwrap();
    }

    fn bytes(&mut self, n: &[u8], text: &[u8]) {
        match *n {
            [a] => {
                self.put("first-one", n, text, memchr::memchr(a, text));
                self.put("last-one", n, text, memchr::memrchr(a, text));
            }
            [a, b] => {
                self.put("first-two", n, text, memchr::memchr2(a, b, text));
                self.put("last-two", n, text, memchr::memrchr2(a, b, text));
            }
            [a, b, c] => {
                self.put("first-three", n, text, memchr::memchr3(a, b, c, text));
                self.put("last-three", n, text, memchr::memrchr3(a, b, c, text));
            }
            _ => unreachable!(),
        }
    }

    fn text(&mut self, needle: &[u8], text: &[u8]) {
        self.put("find", needle, text, memchr::memmem::find(text, needle));
        self.put("rfind", needle, text, memchr::memmem::rfind(text, needle));
    }
}

fn padded(text: &str, byte: char) -> Vec<Vec<u8>> {
    let front = (0..515).map(|i| [byte.to_string().repeat(i).as_str(), text].concat().into_bytes());
    let back = (1..515).map(|i| [text, byte.to_string().repeat(i).as_str()].concat().into_bytes());
    front.chain(back).collect()
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % limit
    }
}

fn main() {
    let mut out = Out(Box::new(std::io::BufWriter::new(std::io::stdout())));
    for (text, needles) in BYTES {
        for hay in padded(text, '%') {
            out.bytes(needles, &hay);
        }
    }
    for (needle, text) in TEXTS {
        for hay in padded(text, '@') {
            out.text(needle.as_bytes(), &hay);
        }
    }
    let mut random = Random(0x9e3779b97f4a7c15);
    for _ in 0..30000 {
        let size = [20, 100, 600][random.below(3)];
        let size = random.below(size);
        let letters = [1, 2, 3, 20, 256][random.below(5)];
        let text: Vec<u8> = (0..size).map(|_| random.below(letters) as u8).collect();
        let from = random.below(size + 1);
        let len = random.below(40).min(size - from);
        let mut needle = text[from..from + len].to_vec();
        if len > 0 && random.below(3) == 0 {
            needle[random.below(len)] ^= 1;
        }
        out.text(&needle, &text);
        let set: Vec<u8> = (0..1 + random.below(3)).map(|_| random.below(letters + 1) as u8).collect();
        out.bytes(&set, &text);
    }
}
