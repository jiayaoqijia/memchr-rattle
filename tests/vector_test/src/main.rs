// Copyright 2026 The memchr-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Runs the searches over the files named on the command line, which make_vectors.py wrote. Its first
// lines say how to read them.

use memchr::memchr;
use memchr::memchr2;
use memchr::memchr3;
use memchr::memmem;
use memchr::memrchr;
use memchr::memrchr2;
use memchr::memrchr3;

fn hex_digit(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

// Where the word that starts at `from` ends.
fn word(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn bytes_of(shown: &[u8]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut i = 0;
    while i + 1 < shown.len() {
        bytes.push(hex_digit(shown[i]) * 16 + hex_digit(shown[i + 1]));
        i += 2;
    }
    bytes
}

fn place_of(shown: &[u8]) -> Option<usize> {
    if shown == b"-" {
        return None;
    }
    let mut place = 0;
    for &c in shown {
        place = place * 10 + (c - b'0') as usize;
    }
    Some(place)
}

fn search(name: &[u8], n: &[u8], text: &[u8]) -> Option<usize> {
    if name == b"first-one" {
        memchr(n[0], text)
    } else if name == b"first-two" {
        memchr2(n[0], n[1], text)
    } else if name == b"first-three" {
        memchr3(n[0], n[1], n[2], text)
    } else if name == b"last-one" {
        memrchr(n[0], text)
    } else if name == b"last-two" {
        memrchr2(n[0], n[1], text)
    } else if name == b"last-three" {
        memrchr3(n[0], n[1], n[2], text)
    } else if name == b"find" {
        memmem::find(text, n)
    } else {
        memmem::rfind(text, n)
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let mut first = true;
    for path in std::env::args() {
        if first {
            first = false;
            continue;
        }
        let data = match std::fs::read(&path) {
            Ok(v) => v,
            Err(_) => {
                println!("cannot read {}", path);
                std::process::exit(2);
            }
        };
        let mut from = 0;
        while from < data.len() {
            let name_end = word(&data, from);
            let needle_end = word(&data, name_end + 1);
            let text_end = word(&data, needle_end + 1);
            let end = word(&data, text_end + 1);
            let needle = bytes_of(&data[name_end + 1..needle_end]);
            let text = bytes_of(&data[needle_end + 1..text_end]);
            if search(&data[from..name_end], &needle, &text) == place_of(&data[text_end + 1..end]) {
                passed += 1;
            } else {
                failed += 1;
                println!("wrong at byte {}", from);
            }
            from = end + 1;
        }
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed == 0 {
        std::process::exit(1);
    }
}
