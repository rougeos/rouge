# Autocorrect: a word-frequency source we can ship

**State: a study**, and its answer was taken: the lists that ship are made from the source it
recommends (T343, D216; [the crate's README](../../crates/autocorrect/README.md)).

Task T343, its first stage. It follows the autocorrect proposal
([autocorrect.md](autocorrect.md)), decided in
[D216](../../../decisions/D216-autocorrect-for-typing-slips-with-one-spelling-prop.md).

The rule in that proposal needs two lists per language: how frequent each common word is, and
which words are known. The study measured the rule with a list under CC BY-SA, a copyleft license.
The owner asked to try a permissive source first:

> CC BY-SA might be acceptable, but let's try permissive first.

This note reads the terms of each candidate directly and measures the rule again with each one,
using the same program. Its figures sit beside the study's.

## Short answer

**Google Books Ngram (version 20200217, CC BY 3.0)**, with counts summed over 1990 to 2019,
lower-cased, for English and German.

- **It is not worse than the copyleft list.** On every measured list of real misspellings and of
  news slips, the rule fixes as many or more with it, and its corrections are right as often or
  more often.
- **It wrongly changes fewer correct words.** On everyday English prose about 0.11 per 10,000
  words against 0.14 with the copyleft list, read by hand; 0.19 against 0.59 on English web
  text; 0.10 against 0.33 on everyday German.
- **Its one measured weakness is everyday vocabulary.** Books are thin on conversational words
  ("gonna", "texted", "lecker", second-person verb forms in German). So the rule fixes about
  2 points fewer typing slips made in everyday prose: 50.3% against 52.6% in English, 51.3%
  against 53.8% in German.
- **Size per language:** the top 20,000 words with counts, about 120 KB compressed; the top
  300,000 known words, about 630 KB (English) and 740 KB (German) compressed.
- **What it costs:** an attribution line wherever the image or the framework lists its credits.
  Words newer than 2019 are missing (the books end there).

So the permissive source is not clearly worse, and nothing here needs to go back to the owner as
a choice between licenses. One measured variant could recover the 2 points: Tatoeba's sentences,
also permissive, mixed in (section 5.3). It is not recommended, because in German it also
corrects more old and dialect forms.

## 1. The sources and their terms

All were read on 2026-12-21. A source whose terms page could not be read is not confirmed and
not used.

| Source | Terms, as read | Where read | Verdict |
| --- | --- | --- | --- |
| Google Books Ngram, version 20200217 (books scanned by Google; English 1-grams in 24 files, 12.8 GB; German in 8, 7.5 GB) | "Usage: This compilation is licensed under a Creative Commons Attribution 3.0 Unported License." | `https://storage.googleapis.com/books/ngrams/books/datasetsv3.html` | **Permissive, confirmed.** Measured |
| Tatoeba, sentences in English (about 2.0 million) and German (about 790,000) | "These files are released under CC BY 2.0 FR." and "A part of our sentences are also available under CC0 1.0." | `https://tatoeba.org/en/downloads` | **Permissive, confirmed.** Used for measuring (everyday prose) and measured as an addition |
| Leipzig Corpora Collection | Not read. The terms page (`https://wortschatz.uni-leipzig.de/en/usage`) and the download page answer a program with a bot check only. An archived copy was refused too. Search snippets of the page name both CC BY (for the downloaded corpora) and CC BY-NC (for the data in general), which do not agree | — | **Not confirmed, not used** as a source. Its 30,000-sentence samples are still used to measure, as in the study; nothing from them ships |
| Open American National Corpus (OANC), English, 15 million words | Its page says it "is unrestricted in terms of usage and redistribution". The license file in its download is an end-user agreement instead: an indemnity, termination, and "The Licensee may not distribute or reproduce substantively modified versions of the O-ANC Processed Material without the prior written permission of the copyright holders." | `https://anc.org/data/oanc/`, and `OANC/license.txt` in `OANC-1.0.1-UTF8.zip` | **Not used**: the page and the license disagree, and the license is not a permissive one |
| FrequencyWords (OpenSubtitles 2018) | Content CC BY-SA 4.0 (from the study, section 6) | — | Copyleft. The study's list, measured again here for comparison |
| wordfreq | Data CC BY-SA 4.0 (from the study) | — | Copyleft. Not measured |

CC BY 3.0's grant, from its legal code (`https://creativecommons.org/licenses/by/3.0/legalcode`):

> Subject to the terms and conditions of this License, Licensor hereby grants You a worldwide,
> royalty-free, non-exclusive, perpetual (for the duration of the applicable copyright) license
> to exercise the rights in the Work as stated below: […] to create and Reproduce Adaptations
> provided that any such Adaptation […] takes reasonable steps to clearly label, demarcate or
> otherwise identify that changes were made to the original Work. […] to Distribute and Publicly
> Perform Adaptations.

What it asks in return (section 4(b)): keep the copyright notices, and give the author's name,
the title, the address, and "a credit identifying the use of the Work in the Adaptation". For
us, a line in the credits such as: "Word frequencies derived from the Google Books Ngram dataset
(version 20200217), CC BY 3.0: lower-cased, summed over 1990 to 2019, and cut to the most
frequent words."

## 2. How it was measured

The study's program was not kept. It was written again from the study's description (section
2.3) and is now committed: `kit/tests/bench/autocorrect/`. Its README says what it fetches, from
where, and under which license. No data is committed.

- **The checker** is the same: `spellbook` 0.4.2, the checker of the renderer's spell module,
  with LibreOffice's `en_US`, `en_GB` and `de_DE_frami`. The downloaded files hash the same as
  the study's.
- **The rule** is the study's rule P. The typed word is not in the list's top 300,000. One
  candidate is one edit away, keeps the first letter, is in the top 20,000, and is at least
  30 times as frequent as the next. Words with a capital are never corrected.
- **The guards.** The study's own run left out some guards, so the reproduction leaves them out
  too. The comparison of sources applies all of them ("full" in the program): no apostrophe, no
  letter outside the dictionary's alphabet. The block list is not applied in either.
- **New in this note: everyday prose.** Tatoeba's sentences whose id ends in 0 are kept apart
  and never counted into any list: 1.58 million words in English, 615,000 in German. They are
  short sentences of the kind people write to each other. The program measures two things on
  them: the correct words the rule changes, and typing slips made in their words (made the same
  way as the slips in news words).
- **The lists.** Google Books' 1-grams were streamed and reduced to word counts: words of
  letters with no part-of-speech tag, lower-cased. That read 20.3 GB in about 16 minutes on four
  cores at low priority and kept 645 MB. Two lists come from them: counts over 1990 to 2019
  ("Books"), and over all years.

### 2.1 The program reproduces the study

The same list (FrequencyWords) and the study's guards, rule P. Each cell is right / wrong / left
alone, with the share fixed and the share of corrections that are right:

| | Study | This program |
| --- | --- | --- |
| English slips | 1,685 / 47 / 1,563 (51.1%, 97.3%) | 1,830 / 53 / 1,608 (52.4%, 97.2%) |
| Wikipedia's misspellings | 691 / 13 / 1,499 (98.2%) | 691 / 13 / 1,507 (98.2%) |
| Aspell's | 76 / 21 / 403 (78.4%) | 76 / 22 / 415 (77.6%) |
| Children's | 124 / 59 / 831 (67.8%) | 124 / 60 / 972 (67.4%) |
| English news, changes per 10,000 words | 0.5 | 0.73 |
| English web | 1.6 | 1.80 |
| English Wikipedia | 2.2 | 2.33 |
| German slips | 1,582 / 49 / 1,488 (50.7%, 97.0%) | 1,624 / 48 / 1,475 (51.6%, 97.1%) |
| German Wikipedia's typo list | 137 / 9 / 1,021 (93.8%) | 137 / 10 / 1,032 (93.2%) |
| German news | 1.3 | 1.37 |
| German Wikipedia | 1.0 | 1.01 |

The corrections on the real lists match almost to the word. The remaining gaps have two causes.
The slips are random, so a new draw gives different ones. The tokenizer differs slightly: a few
more fragments reach the rule, which accounts for most of the extra changes in news. The program
was trusted for the new lists after this check. (The German typo list read today has 1,200 pairs
against the study's 1,187; the figures here use the study's copy.)

## 3. Results

Rule P with all the guards. "Slips" are synthetic slips in words of news text; "everyday slips"
are slips in words of Tatoeba's held-out sentences. Right / wrong / left alone, then the share
fixed and the share of corrections that are right.

### 3.1 English

| | FrequencyWords (CC BY-SA) | Books 1990–2019 (CC BY) | Books, all years | Books + Tatoeba |
| --- | --- | --- | --- | --- |
| Slips (3,491) | 1,830 / 53 / 1,608 (52.4%, 97.2%) | 1,853 / 41 / 1,597 (53.1%, 97.8%) | 1,793 / 33 / 1,665 (51.4%, 98.2%) | 1,856 / 39 / 1,596 (53.2%, 97.9%) |
| Everyday slips (3,370) | 1,773 / 32 / 1,565 (**52.6%**, 98.2%) | 1,696 / 24 / 1,650 (**50.3%**, 98.6%) | 1,663 / 25 / 1,682 (49.4%, 98.5%) | 1,761 / 23 / 1,586 (52.3%, 98.7%) |
| Wikipedia's misspellings (2,211) | 691 / 13 / 1,507 (31.2%, 98.2%) | 985 / 14 / 1,212 (44.5%, 98.6%) | 888 / 14 / 1,309 (40.2%, 98.5%) | 987 / 16 / 1,208 (44.6%, 98.4%) |
| Aspell's (513) | 76 / 21 / 416 (14.8%, 78.3%) | 87 / 18 / 408 (17.0%, 82.9%) | 78 / 16 / 419 (15.2%, 83.0%) | 87 / 18 / 408 (17.0%, 82.9%) |
| Children's (1,156) | 122 / 60 / 974 (10.5%, 67.0%) | 123 / 53 / 980 (10.6%, 69.9%) | 113 / 57 / 986 (9.8%, 66.5%) | 131 / 53 / 972 (11.3%, 71.2%) |
| Birkbeck's large file (31,268) | 4,633 / 1,542 (14.8%, 75.0%) | 5,099 / 1,463 (16.3%, 77.7%) | 4,990 / 1,446 (16.0%, 77.5%) | 5,173 / 1,515 (16.5%, 77.3%) |
| Changes per 10,000 words: news (588,252 words) | 0.58 | 0.48 | 0.49 | 0.51 |
| Web (529,011) | 1.72 | 1.64 | 1.49 | 1.72 |
| Wikipedia (614,958) | 2.10 | 0.75 | 0.83 | 0.80 |
| Everyday prose (1,577,724) | 0.25 | 0.24 | 0.22 | 0.23 |

### 3.2 German

| | FrequencyWords (CC BY-SA) | Books 1990–2019 (CC BY) | Books, all years | Books + Tatoeba |
| --- | --- | --- | --- | --- |
| Slips (3,147) | 1,624 / 48 / 1,475 (51.6%, 97.1%) | 1,687 / 33 / 1,427 (53.6%, 98.1%) | 1,633 / 29 / 1,485 (51.9%, 98.3%) | 1,672 / 36 / 1,439 (53.1%, 97.9%) |
| Everyday slips (3,289) | 1,771 / 49 / 1,469 (**53.8%**, 97.3%) | 1,686 / 36 / 1,567 (**51.3%**, 97.9%) | 1,645 / 31 / 1,613 (50.0%, 98.2%) | 1,750 / 35 / 1,504 (53.2%, 98.0%) |
| Wikipedia's typo list (1,179) | 135 / 10 / 1,034 (11.5%, 93.1%) | 201 / 7 / 971 (17.1%, 96.6%) | 180 / 7 / 992 (15.3%, 96.3%) | 189 / 8 / 982 (16.0%, 95.9%) |
| Changes per 10,000 words: news (459,234 words) | 1.22 | 0.87 | 0.83 | 0.91 |
| Wikipedia (445,441) | 0.79 | 0.38 | 0.36 | 0.38 |
| Everyday prose (614,556) | 0.73 | 0.54 | 0.47 | 0.63 |

"Changes" count every word the rule changed, including real typos in these texts that it fixed.
The next section separates the two.

## 4. Read by hand: correct words wrongly changed

Every change rule P made with the two main lists was read, on everyday prose, English web and
news, and German news. The words both lists changed were read once; the words only one of them
changed were read apart. Counts are of correct words changed (not of typos fixed, nor of typos
corrected into the wrong word), and are approximate: a few words could go either way.

| Text | FrequencyWords | Books 1990–2019 |
| --- | --- | --- |
| English everyday prose (1.58 M words) | about 22 (**0.14** per 10,000): bewitcher, morae, numerus, reductio, enby, chonky, rehair, repotted, setout, bettong … | about 17 (**0.11**): fleshlight, enby, derpy, carbonite, rehair, toolbag, cartful, setout, bettong … |
| English web (529,011) | about 31 (**0.59**): codecs, schemas, renderer, downloader, sharding, tiering, daycares, www (8 times), rapini into a sexual-violence word … | about 10 (**0.19**): gurls, gzipped, automations, negotiables, signee, undercook, steamin, bitly … |
| English news (588,252) | about 16 (**0.27**): forex, opex, handline, concreter, outlot, www (6 times) … | about 10 (**0.17**): footwears, inactives, papped, signee, concreter, outlot … |
| German everyday prose (614,556) | about 20 (**0.33**): theils, siehest, trinkest, hülfen, vertrüge, schwellte, queere, gscheit … | about 6 (**0.10**): moralischere, kritisier, verbrächte, kennest, jedwem … |
| German news (459,234): German words | about 11 (**0.24**): queere (3 times), heurige, flexen, geklüngelt, büsste, gendert … | about 5 (**0.11**): gezofft, stretchen, gendert, weißeres … |
| German news: other languages and dialect in the sample | about 27: vun (5 times), vum (3 times), onder, veel, spillen … | about 15: kwamen, speelt, woken (twice) … |

With FrequencyWords, the English web and news counts agree with the study's own reading (about
0.5 and 0.2). Books lose fewer correct words for one main reason: they know specialist and
technical vocabulary (codecs, schemas, renderer, qubit, Latin terms, Luxembourgish and Dutch
words in quotations) that subtitles do not. On English Wikipedia, which was not read by hand
here, FrequencyWords changed 90 words that Books left alone, almost all of them such terms.

## 5. The weakness of books, measured

Books are thin on newer and informal words, as the study expected. Here is that weakness,
measured in four ways.

### 5.1 Ranks of everyday words

The rank of a word decides whether the rule may correct into it (the top 20,000) and whether a
typed word is protected (the top 300,000).

| Word | FrequencyWords | Books 1990–2019 |
| --- | --- | --- |
| okay / yeah / hey | 82 / 62 / 102 | 2,200 / 2,931 / 4,659 |
| gonna / wanna / kinda | 96 / 323 / 1,729 | 6,737 / 16,836 / 21,979 |
| selfie / emoji / hashtag | 15,764 / 39,350 / 20,251 | 90,130 / 133,409 / 80,538 |
| covid | not listed (2018) | 1,267,703 (the books end in 2019) |
| app / email / website | 8,494 / 5,521 / 5,356 | 3,497 / 4,023 / 3,723 |
| German: hallo / tschüss / krass | 164 / 1,060 / 4,495 | 3,750 / 39,381 / 33,783 |
| German: smartphone / internet | 36,375 / 2,803 | 13,936 / 1,059 |

One quirk of the source: Google's tokenizer splits "cannot" into "can" and "not", so "cannot"
ranks low in Books. It is a word the dictionary accepts, so this costs only the slips made in it.

### 5.2 The words the rule may correct into

Of the words in everyday prose, these shares are outside Books' top 20,000 but inside
FrequencyWords' (so a slip in them is not fixed with Books):

- **English: 0.91% of words.** Among them: cannot, windshield, apologized, texted, pajamas,
  spaghetti, creepy, freaked, roommate, homesick, kitten, cellphone, snowing.
- **German: 1.64% of words.** Among them: regnen, leihen, hasst, unhöflich, frisst, vermisse,
  lecker, fährst, trinkst, lernst, geregnet.
- The reverse (inside Books' top 20,000 but outside FrequencyWords'): 0.57% in English and
  0.90% in German, mostly written-language words: nodded, reluctantly, glanced, schüttelte,
  flüsterte, errötete.

### 5.3 What it costs

- **Typing slips in everyday prose** (the table's "everyday slips"): Books fix 50.3% against
  52.6% in English, and 51.3% against 53.8% in German. Their corrections are right slightly more
  often (98.6% against 98.2%; 97.9% against 97.3%).
- **Protection of the typed word**: of the words in everyday prose that the dictionary rejects
  and no guard keeps, Books' top 300,000 hold 83% in English (FrequencyWords 78%) and 77% in
  German (79%). So Books protect informal German a little less well, and everything else better.
- **Wrongly changed informal words**, read by hand in everyday prose: a handful on each side.
  With Books: enby, derpy, fleshlight, toolbag in English; gezofft and stretchen in German news.
  With FrequencyWords: enby and chonky in English.
- **Tatoeba mixed in** brings the everyday slips back (52.3% and 53.2%). For each word it takes
  the larger of the two counts per billion words, leaving out Tatoeba's words seen fewer than
  five times, which are as often its typos. It is not recommended. In German it corrects more
  old and dialect forms in everyday prose (trinkest, weinest, ziehest, zehenmal, gscheit), and
  on Wikipedia's typo list it fixes 16.0% against Books' 17.1%. It is also a second attribution,
  and the measure that favors it is partly in its own domain (held-out sentences of the same
  corpus). It stays the known lever if typing slips in chat-like text turn out to matter more.

### 5.4 All years or recent years

Counting all years instead of 1990 to 2019 makes the rule more cautious. It fixes fewer typos
(Wikipedia's misspellings 40.2% against 44.5%; German typo list 15.3% against 17.1%) for about
the same wrong changes. So the recommendation is the recent years.

## 6. Recommendation

**Ship Google Books Ngram, version 20200217, counts summed over 1990 to 2019, lower-cased, per
language: the top 20,000 words with their counts and the top 300,000 words as known words.**

- **Sizes, compressed** (xz, the known words sorted): English 120 KB and 632 KB, German 123 KB
  and 744 KB. The copyleft list measured the same way gives 112 KB and 653 KB (English), 110 KB
  and 764 KB (German). The study's estimate of 75 KB for the first assumed a one-byte frequency
  class instead of the count, which would shrink these too.
- **Against the measured copyleft list:**
  - The same or better on every list of real misspellings and news slips.
  - Fewer correct words wrongly changed in every text read by hand: in English 0.11 against
    0.14 (everyday), 0.19 against 0.59 (web), 0.17 against 0.27 (news); in German 0.10
    against 0.33 (everyday), 0.11 against 0.24 (news).
  - About 2 points fewer slips fixed in everyday prose.
- **Costs accepted:**
  - An attribution line in the credits (CC BY 3.0; text in section 1).
  - Words after 2019 are missing.
  - Conversational words rank lower than people type them.
- **How the lists are made** is in the bench folder (`books_fetch.sh`, `lists.py books`). Making
  them again reads 20 GB. The reduced counts (645 MB) are kept outside the repository by whoever
  makes the lists; the shipped lists are a few hundred kilobytes per language. Where they live
  and how they are pinned is stage 2's question.
- **The study's thresholds stand.** With Books, the rule's 30 times, 20,000 and 300,000 give
  the figures above. Nothing here suggests moving them, but stage 2 should measure again if
  they change.

## 7. What was not measured

- **Apple's correction on macOS**: as in the study, not from here.
- **The block list** (words never corrected into): not applied. With Books, "rapini" was not
  changed into a sexual-violence word (FrequencyWords changed it); the block list is needed
  either way.
- **Leipzig's own word lists**: their terms could not be read.
- **Other languages**: only English and German were measured.
- **Real keystroke slips**: as in the study, the slips are synthetic.
