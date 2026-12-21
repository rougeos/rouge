#!/usr/bin/env python3
"""Reduces one file of Google Books Ngram's 1-grams (version 20200217, gzip, read from standard
input) to word counts: each word made of letters (apostrophes inside allowed) and with no
part-of-speech tag, in lower case, with its count summed over 1990 to 2019 and over all years.

    curl -s URL | python3 -I books_reduce.py OUT      # OUT: word<TAB>count 1990-2019<TAB>count all"""
import gzip, re, sys
from collections import defaultdict

WORD = re.compile(r"^[^\W\d_]+(?:['’][^\W\d_]+)*$")
recent, total = defaultdict(int), defaultdict(int)
with gzip.open(sys.stdin.buffer, "rt", encoding="utf-8", errors="replace") as f:
    for line in f:
        tab = line.find("\t")
        gram = line[:tab]
        if "_" in gram or not WORD.match(gram):
            continue
        r = a = 0
        for year in line[tab + 1:].split("\t"):  # year,matches,volumes
            y, m, _ = year.split(",", 2)
            m = int(m)
            a += m
            if 1990 <= int(y) <= 2019:
                r += m
        k = gram.lower().replace("’", "'")
        recent[k] += r
        total[k] += a
with open(sys.argv[1], "w", encoding="utf-8") as o:
    for k, a in total.items():
        o.write(f"{k}\t{recent[k]}\t{a}\n")
