#!/usr/bin/env python3
# Copyright 2026 The memchr-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
"""Writes tests/vectors/random.txt with answers from Python's own bytes.find and bytes.rfind.

Each line is: function, needle in hex, haystack in hex, and the place or `-`. An empty string is `.`.
In a needle of `one`, `two` or `three`, each byte is one to look for.
"""
import os
import random

random.seed(20261219)
lines = []


def put(name, needle, text, place):
    lines.append(f"{name} {needle.hex() or '.'} {text.hex() or '.'} {'-' if place < 0 else place}")


def single(text, needles):
    for count, name in ((1, "one"), (2, "two"), (3, "three")):
        wanted = bytes(needles[:count])
        found = [p for p in (text.find(bytes([b])) for b in wanted) if p >= 0]
        put("first-" + name, wanted, text, min(found) if found else -1)
        put("last-" + name, wanted, text, max(text.rfind(bytes([b])) for b in wanted))


# A lone hit at each place of each short length, and none.
for size in list(range(0, 70)) + [95, 96, 97, 127, 128, 129, 159, 160, 161, 191, 192, 193, 319, 320, 321]:
    places = range(size) if size < 70 else random.sample(range(size), 12) + [0, size - 1]
    for place in places:
        text = bytearray(random.choice(b"xyz\x80\xff\x00") for _ in range(size))
        text[place] = 7
        single(bytes(text), [7, 8, 9])
    single(bytes(random.choice(b"xyz") for _ in range(size)), [7, 8, 9])

# Many hits, from small alphabets.
for _ in range(3000):
    size = random.choice([random.randrange(40), random.randrange(400), random.randrange(2000)])
    letters = bytes(random.sample(range(256), random.choice([2, 4, 30, 200])))
    text = bytes(random.choice(letters) for _ in range(size))
    single(text, [random.choice(letters), random.randrange(256), random.randrange(256)])

# Substrings: cut out of the text, changed in one place, or random.
for _ in range(9000):
    size = random.choice([random.randrange(12), random.randrange(80), random.randrange(700)])
    letters = bytes(random.sample(range(256), random.choice([1, 2, 3, 26])))
    text = bytes(random.choice(letters) for _ in range(size))
    start = random.randrange(size + 1)
    needle = bytearray(text[start : start + random.choice([0, 1, 2, 3, 5, 8, 20, 33, 70])])
    if needle and random.random() < 0.4:
        needle[random.randrange(len(needle))] = random.choice(letters)
    if random.random() < 0.05:
        needle += bytes(random.choice(letters) for _ in range(size))
    needle = bytes(needle)
    put("find", needle, text, text.find(needle))
    put("rfind", needle, text, text.rfind(needle))

folder = os.path.join(os.path.dirname(os.path.abspath(__file__)), "vectors")
os.makedirs(folder, exist_ok=True)
with open(os.path.join(folder, "random.txt"), "w") as out:
    out.write("\n".join(lines) + "\n")
print(len(lines), "cases")
