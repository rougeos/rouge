# Measuring the autocorrect rule

The program behind the figures in `kit/docs/proposals/autocorrect.md` (section 2, T314) and
`kit/docs/proposals/autocorrect-data.md` (T343). It measures the rule with one word-frequency
list at a time:

- real misspellings, with their intended words: right, wrong, left alone;
- synthetic typing slips;
- words wrongly changed per 10,000 words of correct text.

Stage 2 of the proposal turned it into the rule's test: `kit/crates/autocorrect/tests/floors.rs`
measures the same things with the shipped lists, a committed Tatoeba sample and fetched
dictionaries. `lists.py` also writes the files that crate ships and tests with (`ship`, `never`,
`sample`; the crate's README has the commands). Nothing else it reads is committed or shipped.

## Files

| File | What it does |
| --- | --- |
| `fetch.py DATA` | Downloads the inputs below into `DATA`, except Google Books |
| `books_fetch.sh DIR` | Streams Google Books Ngram's English and German 1-grams through `books_reduce.py`, keeping only word counts (about 20 GB read, about 0.6 GB kept, 10 minutes on four cores) |
| `lists.py` | Writes the frequency lists `measure.py` reads (`word<TAB>count`, most frequent first) from FrequencyWords, from the Google Books counts, from Tatoeba, or the larger of several lists' counts; and the files of `kit/crates/autocorrect` (`ship`: a words file; `never`: a never-into list; `sample`: the Tatoeba test sample) |
| `measure.py` | The measurement: prints one JSON object per language and list |
| `dictcheck/` | A small Rust program that asks a Hunspell dictionary about words with `spellbook` 0.4.2, the checker of the renderer's spell module. It is its own Cargo workspace, never a member of kit's |

## Running it

Run on Linux (a build machine) or with `dictcheck` built there. The Python is analysis: it may
run on any machine, under `nice`. Every input is untrusted data, so Python runs with `-I`.

```sh
python3 -I fetch.py DATA
sh books_fetch.sh DATA/books                       # optional: only for the Google Books lists
(cd dictcheck && CARGO_TARGET_DIR=OUT/target cargo build --release --locked)
python3 -I lists.py frequencywords DATA/freq/en_full.txt LISTS/en-frequencywords.tsv
python3 -I lists.py books en DATA/books LISTS/en-books.tsv
python3 -I lists.py tatoeba en DATA/tatoeba/eng_sentences.tsv LISTS/en-tatoeba.tsv
python3 -I lists.py blend LISTS/en-books-tatoeba.tsv LISTS/en-books.tsv LISTS/en-tatoeba.tsv
python3 -I measure.py --lang en --data DATA --list LISTS/en-books.tsv --out OUT \
    --dictcheck "OUT/target/release/dictcheck" [--guards full] [--changes 400]
```

`--dictcheck` is a command line, so the binary may run in a build machine while the Python runs
elsewhere. Its verdicts are cached in `OUT`, so a second list costs a minute of Python.

## Inputs

None of these is committed. Measuring with a source does not make it fit to ship: which sources
may be shipped is in `kit/docs/proposals/autocorrect-data.md`.

| Input | From | License | Used for |
| --- | --- | --- | --- |
| Mitton's misspelling files (`aspell`, `wikipedia`, `holbrook-missp`, `missp`) | Birkbeck, University of London (`www.dcs.bbk.ac.uk/~ROGER/`) | None stated (the Wikipedia list itself is CC BY-SA) | English misspellings with their intended words |
| German Wikipedia's "Liste von Tippfehlern" | `de.wikipedia.org`, read page by page (one request every two seconds) | CC BY-SA 4.0 | German misspellings |
| Leipzig Corpora Collection samples, 30,000 sentences each | `downloads.wortschatz-leipzig.de/corpora/` | Terms page not readable by a program (a bot check), so not confirmed | Correct text: English news 2023, web 2018, Wikipedia 2016; German news 2023, Wikipedia 2021. Also the words the synthetic slips are made in |
| Tatoeba's sentences (English, German) | `downloads.tatoeba.org/exports/per_language/` | CC BY 2.0 FR (some CC0) | A sample of everyday prose (the sentences whose id ends in 0) and a frequency list (all the others) |
| FrequencyWords 2018 (`en_full`, `de_full`) | `github.com/hermitdave/FrequencyWords` | Content CC BY-SA 4.0 | The list the study measured with |
| Google Books Ngram 1-grams, version 20200217 | `storage.googleapis.com/books/ngrams/books/datasetsv3.html` | CC BY 3.0 | A permissive frequency list |
| Hunspell dictionaries `en_US`, `en_GB`, `de_DE_frami` | `github.com/LibreOffice/dictionaries` | Their own (see each README) | The checker's verdicts. `fetch.py` converts the German one to UTF-8, which the checker requires |

## What the guards are

`--guards study`, the default, is the run of the study: it never corrects a word with a capital,
all capitals, a digit, an underscore, a dot, an at sign or a slash. `--guards full` also never
corrects a word with an apostrophe of either kind, or with a letter outside the dictionary's
alphabet or a sign that is not a letter. The study added these after its run, and counted them
by hand. The block list of the proposal (words never corrected into) is not applied.
