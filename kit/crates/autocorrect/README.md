# kit-autocorrect

The rule that corrects a typed word, its word lists and their loader (T343, stage 2; the plan is
in [docs/proposals/autocorrect.md](../../docs/proposals/autocorrect.md), the choice of lists in
[docs/proposals/autocorrect-data.md](../../docs/proposals/autocorrect-data.md) and D216). It
names no renderer and no dictionary: the caller says which words the user's dictionary accepts.
In kit that is the renderer's `rune::spell::accepted_in`, a function our fork does not carry yet
([patches/rune/proposed/spell-accepted-in.patch](../../patches/rune/proposed/spell-accepted-in.patch)).
Nothing calls this crate yet: a field asks for corrections from stage 3.

## The rule

`Words::correction(word, accepted)`, for one language. A word is corrected only when every letter
is a small letter of the language's alphabet (no capital, digit, apostrophe, dot, `@`, `/`, `_`,
nor a letter of another script) and it is at most 32 letters long; the dictionary rejects it; the
list does not know it (its top 300,000 words, which hold names, brands and slang that the dictionary
lacks), but for the common slips below; and of the words one edit away that the dictionary accepts
(a letter dropped, added or replaced, two neighbours swapped, keeping the first letter or swapping
the first two), the most frequent is in the list's top 20,000, at least 30 times as frequent as the
next one, and not on the never list.

One change from the rule as the bench measured it: the shipped file holds counts for the top
20,000 only, so a known word outside the top counts as frequent as the last word of the top.
Holding a count class for the others would add about 285 KB a language. Measured with the bench
on the same inputs (right / wrong): English everyday slips 1,657 / 23 against 1,696 / 24, all
slips 1,811 / 35 against 1,853 / 41, changes on news text 24 against 28 and on web text 78
against 87; German slips 1,643 / 31 against 1,687 / 33, news 34 against 40. A little less
corrected, fewer wrong changes.

The common slips: the misspellings frequent in print are among the known words (`teh`, `untill`,
`adress`). A known word outside the top 20,000 is corrected when the correction swaps two
neighbouring letters, drops one of a doubled pair or doubles a letter, and is one of the first
1,000 words. Every other known word stays as typed: `wifi` never becomes `wife`. The owner chose
this form on 2026-12-23 (T343) over the rule without it and over one that corrected any slip into
a common word; the three are measured in docs/proposals/autocorrect.md, section 2.7.

In a field checked in several languages, `correction_in` corrects only when no language's
dictionary accepts the word and the languages' rules agree.

## Where it runs, and what it waits for

On the thread that asks, which may be the interface thread. A correction takes a few hundred
look-ups in sorted lists and one call to `accepted`: 50 to 75 µs a word in a release build on the
arm64 build machine. It waits for nothing:

- the lists are loaded by a [`Library`](src/load.rs) on a thread of its own the first time a
  language is asked for; until they are there, it answers `None` and nothing is corrected;
- `accepted` answers `None` when it does not know (the renderer's dictionary not loaded yet, or
  busy: `accepted_in` takes no lock it would wait for), and then nothing is corrected.

Two languages at once (a field with English and German checked) is the caller's to settle; the
proposal for stage 3 is to correct only when exactly one language's rule gives a correction.

## The files

| File | What | Size |
| --- | --- | --- |
| `data/en.words.gz` | English: 19,959 words with counts per billion, then 271,325 more, sorted and front-coded | 652,744 bytes |
| `data/de.words.gz` | German: 19,985 and 278,130 | 758,390 bytes |
| `data/en.never`, `data/de.never` | words never corrected into: 279 and 66 | 2,367 and 712 bytes |
| `data/NOTICE` | their licences (CC BY 3.0 and CC BY 4.0) and what was changed | |
| `data/SHA256SUMS` | their hashes, checked by the workflow's unit job | |
| `tests/data/*.tatoeba.tsv.gz` | 16,000 held-out Tatoeba sentences a language, for the floors; CC BY 2.0 FR (`tests/data/NOTICE`); never shipped | 307,233 and 375,163 bytes |

The lists and the sample are not under the repository's MIT licence: each is under its own
Creative Commons Attribution licence, with its notice beside it, by the owner's decision
([D221](../../../decisions/D221-attribution-licensed-data-with-notices.md)). The product is to
show the notices.

A words file is gzip of UTF-8 text: a header (`kit-autocorrect words 1 front-coded`, then
`language`, `alphabet`, `source`, `top N`, `known N`, a blank line), the top's `word<TAB>count`
lines in rank order, then the other known words, sorted, each line one character (`'0'` plus how
many characters it shares with the word before, at most 63) and the rest of the word. Loaded, a
language takes about 4 MB (English) to 5 MB (German): the others in one sorted string with
offsets (3.2 and 4.1 MB), the top in a hash map (about 1 MB, estimated).

They are made from the Google Books 1-grams by the bench's tools
([tests/bench/autocorrect](../../tests/bench/autocorrect/README.md)): `books_fetch.sh` and
`books_reduce.py` reduce the dataset to counts (about 20 GB fetched, 645 MB kept, never
committed), then

    python3 -I tests/bench/autocorrect/lists.py books LANG COUNTS_DIR LIST
    python3 -I tests/bench/autocorrect/lists.py ship LANG LIST crates/autocorrect/data/LANG.words.gz
    python3 -I tests/bench/autocorrect/lists.py never LANG LDNOOBW_FILE crates/autocorrect/data/LANG.never
    python3 -I tests/bench/autocorrect/lists.py sample LANG TATOEBA_TSV crates/autocorrect/tests/data/LANG.tatoeba.tsv.gz
    (cd crates/autocorrect/data && sha256sum en.words.gz en.never de.words.gz de.never > SHA256SUMS)

`ship` prints the SHA-256 of the text inside each words file, which does not depend on the gzip
library: `b041c522…45f5` for English and `fcfceec8…6aaf` for German on 2026-12-21.

Where they are found at run time ([src/load.rs](src/load.rs)): the folders of
`KIT_AUTOCORRECT_DIR` (separated by `:`), then `/usr/share/rouge-kit/autocorrect`. On the image,
the OS element that builds the native module is to install `data/*.words.gz` and `data/*.never`
there and `data/NOTICE` beside the other licences (for the OS coordinator). In development,
`KIT_AUTOCORRECT_DIR` names this `data/` folder; the launcher sets it when unset, as it does the
fonts (`packages/cli/node/launch.mjs`). On macOS nothing is corrected yet (the system's own
correction, D216, is not built) and these files are read only by the canvas's stand-in for the
dictionary (T343, a dev setting).

## Tests

- Every run, offline (`cargo test -p kit-autocorrect`, in the unit job): the rule's mechanics on
  hand-made lists (`tests/rule.rs`), the shipped files (`tests/data.rs`), and the files' hashes
  (`sha256sum -c`, a stage of the unit job).
- The floors (`tests/floors.rs`, ignored by a plain `cargo test`): the rule with the shipped
  lists and LibreOffice's `en_US` and `de_DE_frami` dictionaries, fetched at a pinned commit and
  hash by `tests/fetch-dictionaries.sh` (never committed: the German one is under the GPL), on
  slips made from the Tatoeba sample, on the sample's own sentences, and, for English, on our
  specs and decisions. `tests/floors.sh` runs them; the workflow does, in a job of its own, when
  a branch changes this crate, on `[autocorrect]` in the head commit's message, or when started
  by hand with `autocorrect` ticked (the weekly performance review). Measured on 2026-12-21, and
  the floors a little below:

| | Slips corrected | Corrections right | Changes per 10,000 words |
| --- | --- | --- | --- |
| English | 49.3% (floor 47%) | 98.6% (97.5%) | 0.24 on the sample (ceiling 0.5); 4.25 on our docs (5.0) |
| German | 51.2% (49%) | 98.2% (97%) | 0.64 on the sample (1.0) |

  With the ratio loosened from 30 to 3, all three fail (precision 96.2% and 95.3%, 6.01 changes
  per 10,000 words of our docs). The changes on the sample are typos of the sample's own
  (`unusued`, `freudlich`). On our docs they are mostly names of software and terms of the trade
  typed in small letters (`envd` to `end`, 59 times; `restic` to `rustic`, 52; `repart` to
  `report`), with a few real typos (`fundations`, `negociable`).
