#!/usr/bin/env python3
"""Downloads what measure.py reads into DATA, in the layout it expects (README.md lists each
source, its license and what it is used for). A file already there is kept. Google Books Ngram is
fetched apart, by books_fetch.sh (20 GB streamed). Nothing here is committed or shipped.

    python3 -I fetch.py DATA"""
import bz2, os, re, shutil, sys, tarfile, time, urllib.parse, urllib.request

UA = {"User-Agent": "spelling-measurement/0.2 (research; one request at a time)"}
MITTON = "https://www.dcs.bbk.ac.uk/~ROGER/"
FREQ = "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/"
DICTS = "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/"
LEIPZIG = "https://downloads.wortschatz-leipzig.de/corpora/"
TATOEBA = "https://downloads.tatoeba.org/exports/per_language/"
SAMPLES = ["eng_news_2023_30K", "eng-com_web-public_2018_30K", "eng_wikipedia_2016_30K",
           "deu_news_2023_30K", "deu_wikipedia_2021_30K"]


def get(url, path):
    if os.path.exists(path) and os.path.getsize(path) > 0:
        return True
    os.makedirs(os.path.dirname(path), exist_ok=True)
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=120) as r, open(path + ".part", "wb") as f:
            shutil.copyfileobj(r, f)
    except Exception as e:  # noqa: BLE001: report and go on with the other sources
        print("could not fetch", url, "-", e)
        return False
    os.replace(path + ".part", path)
    print("fetched", url)
    return True


def german_typos(path):
    """German Wikipedia's "Liste von Tippfehlern": its {{Tippfehler|wrong|right}} pairs, without
    wildcards or spaces, as wrong<TAB>right lines. No user names are kept."""
    if os.path.exists(path):
        return
    pairs = []
    for letter in "ABCDEFGHIJKLMNOPQRSTUVWXYZ":
        url = "https://de.wikipedia.org/w/index.php?" + urllib.parse.urlencode(
            {"title": f"Wikipedia:Liste von Tippfehlern/{letter}", "action": "raw"})
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=30) as r:
                text = r.read().decode("utf-8")
        except Exception as e:  # noqa: BLE001
            print("could not fetch the typo list's page", letter, "-", e)
            time.sleep(5)
            continue
        for m in re.finditer(r"\{\{[Tt]ippfehler\|([^|}]+)\|([^|}]+)", text):
            w, c = m.group(1).strip(), m.group(2).strip()
            if not any(ch in w + c for ch in "*+ ?[]()"):
                pairs.append((w, c))
        time.sleep(2)
    with open(path, "w", encoding="utf-8") as f:
        for w, c in dict.fromkeys(pairs):
            f.write(f"{w}\t{c}\n")
    print(len(set(pairs)), "German typo pairs")


def main():
    data = sys.argv[1]
    for name in ["aspell.dat", "wikipedia.dat", "holbrook-missp.dat", "missp.dat"]:
        get(MITTON + name, os.path.join(data, "typos", name))
    german_typos(os.path.join(data, "typos", "de_wiki_typos.tsv"))
    for lang in ["en", "de"]:
        get(f"{FREQ}{lang}/{lang}_full.txt", os.path.join(data, "freq", f"{lang}_full.txt"))
    for sub, name in [("en", "en_US"), ("en", "en_GB"), ("de", "de_DE_frami")]:
        for ext in ["aff", "dic"]:
            get(f"{DICTS}{sub}/{name}.{ext}", os.path.join(data, "dict", f"{name}.{ext}"))
    # The checker reads UTF-8 only: the German dictionary is ISO 8859-1.
    for ext in ["aff", "dic"]:
        p = os.path.join(data, "dict", f"de_DE_frami.{ext}")
        raw = open(p, "rb").read()
        try:
            raw.decode("utf-8")
        except UnicodeDecodeError:
            text = raw.decode("latin-1")
            if ext == "aff":
                text = text.replace("SET ISO8859-1", "SET UTF-8", 1)
            open(p, "w", encoding="utf-8").write(text)
    for s in SAMPLES:
        tgz = os.path.join(data, "text", s + ".tar.gz")
        if get(LEIPZIG + s + ".tar.gz", tgz) and not os.path.isdir(os.path.join(data, "text", "x", s)):
            with tarfile.open(tgz) as t:
                t.extractall(os.path.join(data, "text", "x"), filter="data")
    for code in ["eng", "deu"]:
        bz = os.path.join(data, "tatoeba", f"{code}_sentences.tsv.bz2")
        tsv = bz[:-4]
        if get(f"{TATOEBA}{code}/{code}_sentences.tsv.bz2", bz) and not os.path.exists(tsv):
            with bz2.open(bz, "rb") as i, open(tsv, "wb") as o:
                shutil.copyfileobj(i, o)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main()
