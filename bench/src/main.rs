// Copyright 2026 The memchr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the searches. This file also compiles against the Rust crate `memchr`, with which it compares:
// see README.md.

use memchr::memchr;
use memchr::memchr3;
use memchr::memmem;
use memchr::memrchr;
use std::hint::black_box;
use std::time::Instant;

// Text of words from a small alphabet, without `z`, `q` or capitals.
fn text(size: usize) -> Vec<u8> {
    let letters = b"etaoin shrdlu cmfwyp etaoin e t a";
    let mut v: Vec<u8> = Vec::new();
    let mut x: u32 = 0x2545f491;
    let mut i = 0;
    while i < size {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        v.push(letters[(x >> 16) as usize % letters.len()]);
        i += 1;
    }
    v
}

fn report(name: &str, size: usize, rounds: usize, start: Instant) {
    let nanos = start.elapsed().as_nanos() as u64;
    let tenths = nanos * 10 / rounds as u64;
    println!("{:<34} {:>8} bytes {:>9}.{} ns", name, size, tenths / 10, tenths % 10);
}

fn main() {
    let sizes = [3, 12, 24, 60, 250, 1000, 16000, 1000000];
    for size in sizes {
        let hay = text(size);
        let rounds = 400000000 / (size + 40);
        let mut sum = 0;

        let start = Instant::now();
        for _ in 0..rounds {
            sum += memchr(black_box(b'z'), black_box(&hay)).is_none() as usize;
        }
        report("memchr, absent", size, rounds, start);

        let start = Instant::now();
        for _ in 0..rounds {
            sum += memrchr(black_box(b'z'), black_box(&hay)).is_none() as usize;
        }
        report("memrchr, absent", size, rounds, start);

        let start = Instant::now();
        for _ in 0..rounds {
            sum += memchr3(black_box(b'z'), b'q', b'X', black_box(&hay)).is_none() as usize;
        }
        report("memchr3, absent", size, rounds, start);

        let start = Instant::now();
        for _ in 0..rounds / 4 {
            sum += memmem::find(black_box(&hay), black_box(b"needle")).is_none() as usize;
        }
        report("memmem::find, absent", size, rounds / 4, start);
        black_box(sum);
    }

    // Each `w` in turn, which is about every 33 bytes.
    let hay = text(1000000);
    let mut hits = 0;
    let start = Instant::now();
    for _ in 0..40 {
        let mut from = 0;
        while let Some(i) = memchr(b'w', &hay[from..]) {
            hits += 1;
            from += i + 1;
        }
    }
    report("memchr, each hit in turn", hay.len(), hits, start);
    black_box(hits);
}
