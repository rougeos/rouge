#!/usr/bin/env python3
"""The autocorrect rule of kit/docs/proposals/autocorrect.md (section 2), measured with one
word-frequency list (T314, T343). For each language it reports what rules M and P do to:

  - real misspellings with their intended words (Mitton's lists; German Wikipedia's typo list):
    corrected right, corrected wrong, left alone;
  - synthetic typing slips (a neighboring key instead of the right one, a neighboring key added, a
    letter dropped, two letters swapped, a quarter each) made in words drawn from running news
    text, and from everyday prose (held-out Tatoeba sentences), the slips that make another real
    word dropped;
  - correct text (Leipzig samples, held-out Tatoeba sentences): words changed per 10,000 words,
    "other" leaving out British spellings changed to American ones.

The dictionary is asked through a small program (dictcheck/, spellbook 0.4.2, the checker of the
renderer's spell module), given with --dictcheck as a command line: a Linux binary, run in a
build machine. Its verdicts are cached in the output folder, so a second list costs only Python.
Nothing here downloads; README.md says where each input comes from.

    python3 -I measure.py --lang en --data DIR --list FILE --out DIR --dictcheck "CMD"
        [--guards study|full] [--changes N]

The list is `word<TAB>count` lines, most frequent first (lists.py writes them); a word's rank is
its line. --guards study applies the guards of the study's run; full adds the ones the study
added after it (an apostrophe of either kind, a letter outside the dictionary's alphabet).
Prints one JSON object; with --changes it also writes the first N changes of each text."""
import argparse, json, os, random, re, shlex, subprocess, sys, unicodedata

ALPHA = {"en": "abcdefghijklmnopqrstuvwxyz", "de": "abcdefghijklmnopqrstuvwxyzäöüß"}
DICTS = {"en": "en_US", "de": "de_DE_frami"}
KEYS = {  # rows of the keyboard, for neighboring keys
    "en": ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
    "de": ["qwertzuiopü", "asdfghjklöä", "yxcvbnm"],
}
TEXTS = {
    "en": [("news", "eng_news_2023_30K"), ("web", "eng-com_web-public_2018_30K"), ("wikipedia", "eng_wikipedia_2016_30K")],
    "de": [("news", "deu_news_2023_30K"), ("wikipedia", "deu_wikipedia_2021_30K")],
}
TATOEBA = {"en": "eng", "de": "deu"}
RULES = {  # the typed word not in the top `known`; the candidate in the top `top`, `ratio` times the next
    "M": dict(known=50_000, top=20_000, ratio=30),
    "P": dict(known=300_000, top=20_000, ratio=30),
}
SLIPS = 5000


# The dictionary.

class Dictionary:
    """Verdicts of dictcheck, cached on disk (one file per dictionary)."""

    def __init__(self, cmd, aff, dic, cache):
        self.cmd, self.aff, self.dic, self.cache = cmd, aff, dic, cache
        self.known = {}
        if os.path.exists(cache):
            with open(cache, encoding="utf-8") as f:
                for line in f:
                    w, _, v = line.rstrip("\n").rpartition("\t")
                    self.known[w] = v == "1"

    def ask(self, words):
        todo = sorted({w for w in words if w not in self.known and "\n" not in w and "\t" not in w})
        if not todo:
            return
        out = subprocess.run(shlex.split(self.cmd) + [self.aff, self.dic], input="\n".join(todo) + "\n",
                             capture_output=True, text=True, encoding="utf-8", check=True).stdout
        got = {}
        for line in out.splitlines():
            w, _, v = line.rpartition("\t")
            got[w] = v == "1"
        missing = [w for w in todo if w not in got]
        if missing:
            sys.exit(f"dictcheck gave no verdict for {len(missing)} words, e.g. {missing[:3]}")
        self.known.update(got)
        with open(self.cache, "a", encoding="utf-8") as f:
            for w in todo:
                f.write(f"{w}\t{1 if got[w] else 0}\n")

    def __call__(self, w):
        return self.known[w]


# The rule.

def guarded(token, lang, guards):
    """The form of `token` the rule may correct, or None when a guard leaves it alone."""
    if any(c.isdigit() or c in "_@/" for c in token) or "." in token:
        return None
    if guards == "full":
        if "'" in token or "’" in token:
            return None
        if any(c.isalpha() and c.lower() not in ALPHA[lang] for c in token):
            return None
        if any(unicodedata.category(c)[0] != "L" for c in token):
            return None
    if not any(c.isalpha() for c in token):
        return None
    # A word with a capital is never corrected (names; in German, nouns), even the first of a
    # sentence, as in the study's run.
    return token if token.islower() else None


def edits(w, alpha):
    """Words one edit from `w` (dropped, added, replaced letter; two neighbors swapped) that keep its
    first letter, or swap its first two."""
    out = set()
    n = len(w)
    for i in range(1, n):  # dropped
        out.add(w[:i] + w[i + 1:])
    for i in range(0, n - 1):  # swapped
        if w[i] != w[i + 1]:
            out.add(w[:i] + w[i + 1] + w[i] + w[i + 2:])
    for i in range(1, n):  # replaced
        for c in alpha:
            if c != w[i]:
                out.add(w[:i] + c + w[i + 1:])
    for i in range(1, n + 1):  # added
        for c in alpha:
            out.add(w[:i] + c + w[i:])
    out.discard(w)
    out.discard("")
    return out


class Rule:
    def __init__(self, lang, ranks, counts, d):
        self.lang, self.ranks, self.counts, self.d = lang, ranks, counts, d
        self.cands = {}

    def prepare(self, forms):
        """Asks the dictionary about every candidate of every form at once."""
        need = set()
        for w in forms:
            if w not in self.cands:
                self.cands[w] = edits(w, ALPHA[self.lang])
                need |= self.cands[w]
        self.d.ask(need)

    def correct(self, w, rule):
        """The correction of `w` (already guarded, already rejected by the dictionary) or None."""
        p = RULES[rule]
        r = self.ranks.get(w)
        if r is not None and r < p["known"]:
            return None
        found = sorted(((self.counts.get(c, 0), c) for c in self.cands[w] if self.d(c)), reverse=True)
        if not found or found[0][0] == 0:
            return None
        best, c = found[0]
        if self.ranks[c] >= p["top"]:
            return None
        if len(found) > 1 and best < p["ratio"] * found[1][0]:
            return None
        return c


# The inputs.

def read_list(path):
    ranks, counts = {}, {}
    with open(path, encoding="utf-8") as f:
        for i, line in enumerate(f):
            w, _, n = line.rstrip("\n").partition("\t")
            if w and w not in ranks:
                ranks[w] = i
                counts[w] = int(n)
    return ranks, counts


def read_mitton(path):
    """Birkbeck's format: `$intended` lines, then misspellings (with a count in some files)."""
    pairs, intended = {}, None
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            if line.startswith("$"):
                intended = line[1:]
                continue
            if intended in (None, "?"):
                continue
            typo = line.split()[0]
            pairs.setdefault(typo, set()).add(intended)
    return pairs


def read_tsv_pairs(path):
    pairs = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#"):
                continue
            w, _, c = line.rstrip("\n").partition("\t")
            if w and c:
                pairs.setdefault(w, set()).add(c)
    return pairs


EDGE = re.compile(r"^[\W_]+|[\W_]+$")


def tokens(sentence):
    """Words of a sentence: split on anything that is not a letter, a digit, an apostrophe, a dot,
    an at sign, a slash or an underscore (the last five are for the guards), with what is not a
    letter or a digit stripped at the edges."""
    out = []
    for t in re.split(r"[^\w'’.@/]+", sentence):
        t = EDGE.sub("", t)
        if t and any(c.isalpha() for c in t):
            out.append(t)
    return out


def leipzig(data, name):
    path = os.path.join(data, "text", "x", name, f"{name}-sentences.txt")
    with open(path, encoding="utf-8") as f:
        return [line.rstrip("\n").split("\t", 1)[1] for line in f if "\t" in line]


def tatoeba_held_out(data, lang):
    """Tatoeba's sentences whose id ends in 0: never counted by lists.py, kept for measuring."""
    path = os.path.join(data, "tatoeba", f"{TATOEBA[lang]}_sentences.tsv")
    if not os.path.exists(path):
        return None
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 3 and parts[0].isdigit() and int(parts[0]) % 10 == 0:
                out.append(parts[2])
    return out


# The slips.

def neighbors(lang):
    """Each letter's neighboring keys: beside it, and the two above and below it (the rows are
    staggered, each a little to the right of the one below: s touches w, e, z and x)."""
    rows = KEYS[lang]
    out = {}
    for r, row in enumerate(rows):
        for i, c in enumerate(row):
            near = [(r, i - 1), (r, i + 1), (r - 1, i), (r - 1, i + 1), (r + 1, i - 1), (r + 1, i)]
            out[c] = "".join(rows[rr][ii] for rr, ii in near if 0 <= rr < len(rows) and 0 <= ii < len(rows[rr]))
    return out


def make_slips(words, lang, rng):
    near = neighbors(lang)
    out = []
    while len(out) < SLIPS:
        w = rng.choice(words)
        kind = rng.randrange(4)
        i = rng.randrange(len(w))
        if kind == 0 and near.get(w[i]):
            s = w[:i] + rng.choice(near[w[i]]) + w[i + 1:]
        elif kind == 1 and near.get(w[i]):
            s = w[:i + 1] + rng.choice(near[w[i]]) + w[i + 1:]
        elif kind == 2 and len(w) > 2:
            s = w[:i] + w[i + 1:]
        elif kind == 3 and len(w) > 2 and i < len(w) - 1 and w[i] != w[i + 1]:
            s = w[:i] + w[i + 1] + w[i] + w[i + 2:]
        else:
            continue
        out.append((s, w))
    return out


# The measurement.

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--lang", required=True, choices=["en", "de"])
    ap.add_argument("--data", required=True)
    ap.add_argument("--list", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--dictcheck", required=True)
    ap.add_argument("--guards", default="study", choices=["study", "full"])
    ap.add_argument("--changes", type=int, default=0)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    lang = a.lang
    dd = os.path.join(a.data, "dict")
    d = Dictionary(a.dictcheck, os.path.join(dd, DICTS[lang] + ".aff"), os.path.join(dd, DICTS[lang] + ".dic"),
                   os.path.join(a.out, f"verdicts-{DICTS[lang]}.tsv"))
    gb = None
    if lang == "en" and os.path.exists(os.path.join(dd, "en_GB.aff")):
        gb = Dictionary(a.dictcheck, os.path.join(dd, "en_GB.aff"), os.path.join(dd, "en_GB.dic"),
                        os.path.join(a.out, "verdicts-en_GB.tsv"))
    ranks, counts = read_list(a.list)
    rule = Rule(lang, ranks, counts, d)
    result = {"lang": lang, "list": os.path.basename(a.list), "list_words": len(ranks), "guards": a.guards}

    # Typo lists.
    t = os.path.join(a.data, "typos")
    lists = ([("slips", None), ("wikipedia", read_mitton(os.path.join(t, "wikipedia.dat"))),
              ("aspell", read_mitton(os.path.join(t, "aspell.dat"))),
              ("children", read_mitton(os.path.join(t, "holbrook-missp.dat"))),
              ("birkbeck", read_mitton(os.path.join(t, "missp.dat")))]
             if lang == "en" else [("slips", None), ("wikipedia", read_tsv_pairs(os.path.join(t, "de_wiki_typos.tsv")))])

    # The slips are made from words of the news sample and, where it is there, of the held-out
    # Tatoeba sentences (everyday prose: the words people type in messages).
    made = {}

    def slip_pairs(sentences, name):
        pool = [w for s in sentences for w in tokens(s) if w.islower() and all(c in ALPHA[lang] for c in w) and len(w) >= 2]
        slips = make_slips(pool, lang, random.Random(314))
        d.ask({s for s, _ in slips})
        made[name] = slips
        pairs = {}
        for s, w in slips:
            pairs.setdefault(s, set()).add(w)
        return pairs

    lists = [(n, slip_pairs(leipzig(a.data, TEXTS[lang][0][1]), n) if n == "slips" else p) for n, p in lists]
    tat = tatoeba_held_out(a.data, lang)
    if tat:
        lists.insert(1, ("slips_everyday", slip_pairs(tat, "slips_everyday")))
    for name, pairs in lists:
        d.ask(pairs.keys())
        rejected = {w: c for w, c in pairs.items() if not d(w)}
        forms = {w: guarded(w, lang, a.guards) for w in rejected}
        rule.prepare(f for f in forms.values() if f)
        for r in RULES:
            right = wrong = 0
            for w, intended in rejected.items():
                f = forms[w]
                c = rule.correct(f, r) if f else None
                if c is None:
                    continue
                if c in intended or c in {i.lower() for i in intended}:
                    right += 1
                else:
                    wrong += 1
            n = len(rejected)
            entry = dict(rejected=n, right=right, wrong=wrong, alone=n - right - wrong,
                         fixed=round(right / n, 4) if n else None,
                         precision=round(right / (right + wrong), 4) if right + wrong else None)
            if name in made:
                entry["made"] = len(made[name])
                entry["real_words_dropped"] = sum(1 for s, _ in made[name] if d(s))
            result.setdefault(name, {})[r] = entry

    # Correct text.
    texts = [(n, leipzig(a.data, f)) for n, f in TEXTS[lang]]
    if tat:
        texts.append(("tatoeba", tat))
    stem = os.path.splitext(os.path.basename(a.list))[0]
    for name, sentences in texts:
        toks = [w for s in sentences for w in tokens(s)]
        d.ask(set(toks))
        forms = {w: guarded(w, lang, a.guards) for w in set(toks) if not d(w)}
        forms = {w: f for w, f in forms.items() if f}
        rule.prepare(set(forms.values()))
        if gb:
            gb.ask(forms.keys())
        open_ = [w for w in toks if w in forms]
        entry = {"words": len(toks), "rejected": sum(1 for w in toks if not d(w)), "open": len(open_)}
        # Protection: of the tokens the dictionary rejects and no guard keeps, the share that the
        # list's top 50,000 and 300,000 hold (the rule leaves those alone).
        for k in (50_000, 300_000):
            entry[f"open_in_top_{k}"] = round(sum(1 for w in open_ if ranks.get(w, 10**9) < k) / len(open_), 4) if open_ else None
        for r in RULES:
            changes = [(w, c) for w in open_ for c in [rule.correct(forms[w], r)] if c]
            other = sum(1 for w, _ in changes if not (gb and gb(w)))
            entry[r] = dict(changes=len(changes), per_10k=round(len(changes) * 10_000 / len(toks), 2),
                            other=other, other_per_10k=round(other * 10_000 / len(toks), 2))
            if a.changes and r == "P":
                with open(os.path.join(a.out, f"changes-{lang}-{name}-{stem}.tsv"), "w", encoding="utf-8") as f:
                    for w, c in changes[: a.changes]:
                        f.write(f"{w}\t{c}\t{'british' if gb and gb(w) else ''}\n")
        result.setdefault("text", {})[name] = entry
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()
