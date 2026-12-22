#!/usr/bin/env python3
"""Writes the word-frequency lists measure.py reads: `word<TAB>count` lines, lower case, most
frequent first. Each source's counts are made comparable by writing them per billion words.

    python3 -I lists.py frequencywords FILE OUT       # FrequencyWords' `word count` lines
    python3 -I lists.py books LANG DIR OUT [--years recent|all]
                                                      # books_reduce.py's counts-LANG-*.tsv in DIR
    python3 -I lists.py tatoeba LANG FILE OUT         # Tatoeba's sentences, held-out ones left out
    python3 -I lists.py blend OUT LIST LIST... [--floor LIST PER_BILLION]
                                                      # the larger of the lists' counts, word by word
    python3 -I lists.py ship LANG LIST OUT            # the file kit-autocorrect reads (LANG.words.gz)
    python3 -I lists.py never LANG LDNOOBW_FILE OUT   # its never-into list (LANG.never)
    python3 -I lists.py sample LANG FILE OUT          # its tests' Tatoeba sample (LANG.tatoeba.tsv.gz)

A word is letters, with apostrophes inside (straight or curly, written straight). Tatoeba's
sentences whose id ends in 0 are never counted: measure.py keeps them to measure with."""
import glob, os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from measure import tokens  # noqa: E402

WORD = re.compile(r"^[^\W\d_]+(?:'[^\W\d_]+)*$")


def write(counts, out):
    total = sum(counts.values())
    rows = sorted(((n, w) for w, n in counts.items() if n > 0), key=lambda x: (-x[0], x[1]))
    with open(out, "w", encoding="utf-8") as f:
        for n, w in rows:
            f.write(f"{w}\t{max(1, round(n * 1e9 / total))}\n")
    print(out, len(rows), "words,", total, "counted")


def norm(w):
    w = w.lower().replace("’", "'")
    return w if WORD.match(w) and all(c.isalpha() or c == "'" for c in w) else None


def frequencywords(path, out):
    """Kept as the study read it: every line, in its order, so that ranks are the same."""
    n_in = 0
    with open(path, encoding="utf-8") as f, open(out, "w", encoding="utf-8") as o:
        for line in f:
            w, _, n = line.strip().rpartition(" ")
            if w and n.isdigit():
                o.write(f"{w}\t{n}\n")
                n_in += 1
    print(out, n_in, "words")


def books(lang, d, out, years):
    col = 1 if years == "recent" else 2
    counts = {}
    for p in sorted(glob.glob(os.path.join(d, f"counts-{lang}-*.tsv"))):
        with open(p, encoding="utf-8") as f:
            for line in f:
                parts = line.rstrip("\n").split("\t")
                w = norm(parts[0])
                if w:
                    counts[w] = counts.get(w, 0) + int(parts[col])
    write(counts, out)


def tatoeba(lang, path, out):
    code = {"en": "eng", "de": "deu"}[lang]
    counts = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split("\t")
            if len(parts) < 3 or parts[1] != code or not parts[0].isdigit() or int(parts[0]) % 10 == 0:
                continue
            for t in tokens(parts[2]):
                w = norm(t)
                if w:
                    counts[w] = counts.get(w, 0) + 1
    write(counts, out)


def blend(out, paths, floor=None):
    """The larger count per billion, word by word. With `floor` (a list and a count per billion),
    a word of that list below the floor is left out of it: a small corpus's rare words are as often
    its typos, which would otherwise join the known words."""
    counts = {}
    for p in paths:
        with open(p, encoding="utf-8") as f:
            for line in f:
                w, _, n = line.rstrip("\n").partition("\t")
                n = int(n)
                if floor and p == floor[0] and n < floor[1]:
                    continue
                counts[w] = max(counts.get(w, 0), n)
    write(counts, out)


ALPHABETS = {"en": "abcdefghijklmnopqrstuvwxyz", "de": "abcdefghijklmnopqrstuvwxyzäöüß"}
TOP, KNOWN = 20_000, 300_000


def ship(lang, path, out):
    """The data file of kit/crates/autocorrect: a header, the top 20,000 words in rank order with
    their counts per billion, then the rest of the top 300,000, sorted and front-coded (each line
    is one character, '0' plus the number of leading characters it shares with the line before,
    at most 63, then the rest of the word). Ranks are taken over the
    whole list; words with a letter outside the language's alphabet are then left out, since the
    rule never looks them up (its guards refuse such a typed word, and its candidates are made of
    the alphabet's letters). Written with gzip at level 9 and no time stamp."""
    import gzip
    alphabet = ALPHABETS[lang]
    letters = set(alphabet)
    top, rest = [], []
    with open(path, encoding="utf-8") as f:
        for i, line in enumerate(f):
            if i >= KNOWN:
                break
            w, _, n = line.rstrip("\n").partition("\t")
            if not set(w) <= letters:
                continue
            (top if i < TOP else rest).append((w, n))
    head = [
        "kit-autocorrect words 1 front-coded",
        f"language {lang}",
        f"alphabet {alphabet}",
        "source Google Books Ngram, version 20200217, 1-grams of 1990 to 2019, lower-cased, CC BY 3.0 (NOTICE)",
        f"top {len(top)}",
        f"known {len(top) + len(rest)}",
        "",
    ]
    coded, prev = [], ""
    for w in sorted(w for w, _ in rest):
        k = 0
        while k < min(len(w), len(prev), 63) and w[k] == prev[k]:
            k += 1
        coded.append(chr(48 + k) + w[k:])
        prev = w
    body = "\n".join(head) + "\n" + "".join(f"{w}\t{n}\n" for w, n in top) + "".join(f"{c}\n" for c in coded)
    raw = body.encode("utf-8")
    with open(out, "wb") as o:
        o.write(gzip.compress(raw, compresslevel=9, mtime=0))
    import hashlib
    print(out, f"{len(top)} top, {len(top) + len(rest)} known, {len(raw)} bytes, sha256 of the text {hashlib.sha256(raw).hexdigest()}")


def never(lang, path, out):
    """The single words of the List of Dirty, Naughty, Obscene, and Otherwise Bad Words, lower-cased."""
    with open(path, encoding="utf-8") as f:
        words = sorted({w.strip().lower() for w in f if w.strip() and " " not in w.strip()})
    with open(out, "w", encoding="utf-8") as o:
        o.write(f"# Words the rule never corrects into ({lang}): the single words of the List of Dirty, Naughty, "
                "Obscene, and Otherwise Bad Words, commit 5faf2ba4, lower-cased. CC BY 4.0: see NOTICE.\n")
        for w in words:
            o.write(w + "\n")
    print(out, len(words), "words")


SAMPLE = 16_000


def sample(lang, path, out):
    """Held-out Tatoeba sentences (id ending in 0, never counted into a list), every Nth by id so
    that SAMPLE remain: `id<TAB>sentence` lines, gzip at level 9 with no time stamp."""
    import gzip
    code = {"en": "eng", "de": "deu"}[lang]
    held = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 3 and parts[1] == code and parts[0].isdigit() and int(parts[0]) % 10 == 0:
                held.append((int(parts[0]), parts[2]))
    held.sort()
    picked = held[:: max(1, len(held) // SAMPLE)][:SAMPLE]
    raw = "".join(f"{i}\t{t}\n" for i, t in picked).encode("utf-8")
    with open(out, "wb") as o:
        o.write(gzip.compress(raw, compresslevel=9, mtime=0))
    print(out, len(picked), "sentences of", len(held), "held out")


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[0] == "frequencywords":
        frequencywords(a[1], a[2])
    elif a[0] == "books":
        books({"en": "eng", "de": "ger"}[a[1]], a[2], a[3], a[5] if len(a) > 5 and a[4] == "--years" else "recent")
    elif a[0] == "tatoeba":
        tatoeba(a[1], a[2], a[3])
    elif a[0] == "never":
        never(a[1], a[2], a[3])
    elif a[0] == "sample":
        sample(a[1], a[2], a[3])
    elif a[0] == "ship":
        ship(a[1], a[2], a[3])
    elif a[0] == "blend":
        if "--floor" in a:
            i = a.index("--floor")
            blend(a[1], a[2:i], (a[i + 1], int(a[i + 2])))
        else:
            blend(a[1], a[2:])
    else:
        sys.exit(__doc__)
