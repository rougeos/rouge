# Autocorrect in text fields (a proposal)

**State: built** (T343; decided in D216). How it works now is in [the crate's
README](../../crates/autocorrect/README.md).

> Decided on 2026-12-21 ([D216](../../../decisions/D216-autocorrect-for-typing-slips-with-one-spelling-prop.md)): the owner took the recommendation on each of the five points of section 8, with a permissive source for the frequency data tried first.

Task T314. The owner, 2026-12-21:

> New task, since we're going to use the spellcheck package:
> 1. Can we have autocorrect support when we have high confidence?
> 2. On macOS, will it use our system or Apple's?

This note says what exists, proposes a rule for "high confidence" and measures it on real
misspellings and on ordinary text, proposes how a correction is shown and taken back, the prop a
developer writes and the user's setting, weighs Apple's engine against ours on macOS, and lists
the data, the licenses and the stages. The choices at the end are the owner's.

## Short answers

1. **Yes**, for a narrow class of mistakes: a typing slip one edit away from one common word
   that stands far above any other. Measured on 1.7 million words of ordinary English text, the
   recommended rule wrongly changed about 0.2 to 0.5 correct words per 10,000 words of news and
   web prose (1.3 in encyclopedic prose full of specialist terms), and fixed about half of typing
   slips, 97% of its corrections right (section 2). Spelling mistakes of people who do not
   know a word's spelling are mostly left alone, on purpose: those are where corrections go wrong.
2. **Today, neither.** Nothing corrects in our fields anywhere, and our fields do not even mark
   misspelled words yet (section 1.1). The recommendation is **Apple's on macOS** (the user's
   own switch, learned words and Apple's correction bubble), ours on our OS and elsewhere, as for
   cursors (D83): section 5.

## 1. What exists today

Read in the renderer's sources at our pin (`3c837460`, `kit/Cargo.toml`) and in `kit/crates`.

### 1.1 Our fields check no spelling yet

The renderer's text field checks spelling only when the element is built with `spellcheck(true)`,
which is off by default ("Off by default; a secure field never checks", `El::spellcheck`).
`kit/crates/backend-rune/src/view.rs` builds every field with `text_input(…)` and never sets it,
and no prop of ours asks for it. So the `hunspell` feature that D211 turned on is compiled into
the module on our image but no field uses it, and on macOS no field asks AppKit either. The
renderer's automatic substitutions (smart quotes, smart dashes, text replacement, below) are off
by default too, and we do not turn them on.

So the first step of any plan here is to turn spell checking on in our fields (section 7, stage 1).

### 1.2 Linux: `rune-spell` over `spellbook`

`crates/rune-spell` (`lib.rs`, `linux.rs`, `hunspell.rs`) gives the field four things:

- **Is a word wrong:** `misspelled(text)` returns the byte ranges of the words that every active
  dictionary rejects (so with English and German both active, a word either accepts is right).
  Checking runs on a worker thread of its own (dictionary loading and parsing included); the frame
  never waits on it. A word is marked once the caret has left it.
- **What is checked:** words of letters (an apostrophe inside), two letters or more, with no
  capital after the first (so no acronyms, no `camelCase`), and nothing in a whitespace-separated
  chunk holding `/ @ \` _ \ = < > { }` or `::` (paths, addresses, code).
- **Suggestions:** `suggest(word)`, at most five, in `spellbook`'s fixed order, which follows
  Nuspell's: the uppercase form, the dictionary's own replacement table (`REP`, common
  misspellings), its similar-letter table (`MAP`), two letters swapped, the keyboard row of the
  dictionary (`KEY`), a letter too many, a letter missing, a letter moved, a wrong letter (`TRY`),
  a doubled pair, two words; then, only when none of the first three methods found anything,
  "n-gram" suggestions from a scan of the whole word list. **There is no score, no distance and no
  probability**: the order is the order of the methods, and the API does not say which method
  produced a suggestion or whether `spellbook` considered its result "high quality" (it tracks
  that internally to decide whether to run the n-gram step).
- **Learning:** `learn(word)` adds the word to every loaded dictionary, **in memory, in that app
  only, and only until it quits** (at most 4,096 words). There is no personal dictionary on disk
  on Linux.
- **Languages:** the dictionaries found in the Hunspell search path (`DICPATH`, the user's and the
  system's `hunspell` folders, `/usr/share/hunspell`), chosen from `LANGUAGE`, `LC_ALL`,
  `LC_MESSAGES` and `LANG`, with US English added when none of them is English; or set by the app
  (`set_languages`). On our images these are freedesktop-sdk's LibreOffice set, 63 languages, about
  280 MB (D211, T257).

**No autocorrect anywhere.** The renderer never replaces a word by a suggestion on its own; the
suggestions appear only in the field's menu (with Learn Spelling).

### 1.3 The edit model already has the hook

`crates/rune-edit/src/substitutions.rs` runs, right after a typed character is inserted,
`try_substitute_after_typed`: smart quotes, smart dashes, and a text-replacement table
(`omw` to "On my way!", macOS's Text Replacements). What it already does is most of what an
autocorrect needs:

- it fires when a word ends: a space, Return, or `. , ! ? ; : ) ] } " '` and the closing curly
  quotes, never in the middle of a word;
- each substitution is **its own undo step** (`EditKind::Other`, after `break_history_group`), so
  one Undo restores exactly what was typed and leaves the typed space;
- the caret is placed after the replacement and the boundary character;
- it never runs in a secure field, inside a code block or a code mark, with several carets, past a
  length budget, or across an atomic chip ("pill");
- it runs only for a single character typed: an input method's composition is never touched while
  it is open (`ime.rs`), and a multi-character commit (a Japanese phrase, a Hangul syllable run)
  does not trigger it.

What it lacks for autocorrect: a source of corrections (`rune-edit` does not depend on
`rune-spell`; a callback or a table must be handed to it, as the replacement table is), a memory of
the last correction (for Backspace and the "change back" bubble), a memory of words the user
restored, and an announcement. The renderer has the announcement call (`Tx::announce(text,
LiveRegion)`), and its accessibility tree already flags misspelled runs
(`set_is_spelling_error`).

### 1.4 macOS

- **Spelling marks:** AppKit's shared `NSSpellChecker`, asked for **spelling only**
  (`requestCheckingOfString:…types:NSTextCheckingTypeSpelling…`, asynchronous, off the UI thread),
  suggestions from `guessesForWordRange:…`, Learn Spelling through `learnWord:` (which writes the
  user's system-wide learned words). AppKit chooses each text's language itself.
- **No correction is ever asked for:** the renderer does not call
  `correctionForWordRange:inString:language:inSpellDocumentWithTag:`, does not request
  `NSTextCheckingTypeCorrection`, does not read `isAutomaticSpellingCorrectionEnabled` (the System
  Settings switch "Correct spelling automatically"), and does not report responses
  (`recordResponse:toCorrection:…`).
- **The field is ours, not AppKit's.** It is the renderer's own drawn field, fed by the system's
  text input through winit's `NSTextInputClient`; it is not an `NSTextView` and does not implement
  `NSTextCheckingClient`, so AppKit's own automatic correction (which `NSTextView` and
  `NSTextCheckingController` provide, spec 12, section 2) never runs in it.
- **What it does follow:** the system's Smart Quotes, Smart Dashes and Text Replacement switches
  and the user's replacement list (`system_substitution_prefs`, `user_replacements`), applied by
  the edit model of 1.3; and the Edit menu's Spelling and Grammar submenu has Check Spelling While
  Typing (no Correct Spelling Automatically item).

So today, on macOS, nothing corrects in our fields; spelling marks, once turned on, would be
Apple's.

### 1.5 What a replace-as-you-type touches

| Concern | Where | What is there | What is needed |
| --- | --- | --- | --- |
| The edit | `rune-edit` substitution step | Replace a range when a word ends | A correction source per field |
| Undo | `rune-edit` history | The substitution is its own step | Nothing |
| Backspace right after | `rune-edit` keys | Deletes a character | A "last correction" state: Backspace restores what was typed (section 3) |
| Caret | substitution step | After the replacement and the boundary | Nothing |
| Composition | `ime.rs` | Substitutions never run inside one | Nothing; a check that it stays so |
| The mark and the bubble | renderer paint, our component | A field draws spans and red marks | A short-lived mark under the corrected word; a bubble with the typed word (section 3) |
| Accessibility | renderer | Live announcements; spelling-error runs | An announcement per correction |
| Restored words | none | — | A per-user list of words never corrected again |
| The setting | none on Linux; macOS's switch is not read | — | A system switch, read by the framework |

## 2. A confidence rule, measured

### 2.1 Why the checker's order is not enough

Hunspell-style suggestions have an order but no score, and the first one is often not what was
meant. Taking it always (rule A below) would have changed **75 to 130 words in every 10,000** of
ordinary English text, and picked the wrong word for 15% (Wikipedia's list) to 72% (children's
misspellings) of real misspellings. So "near certain" has to be a rule of its own, built on what
the checker can say for sure: whether a given word is right.

### 2.2 The rule's parts

The rule builds every string one edit away from the typed word (a letter deleted, inserted,
replaced, or two neighbors swapped: Damerau distance 1), keeps those the dictionary accepts (in
the typed word's case), and corrects only when all of these hold:

- **The typed word is unknown twice over**: the dictionary rejects it, and it is not among the
  language's most common words in a large frequency list (a "ceiling on how plausible the typed
  word is": newer words, brands and slang the dictionary lacks are left alone).
- **One candidate stands out**: the most frequent candidate is at least **30 times** as frequent
  as the next, and is among the language's **20,000** most common words.
- **The first letter is kept** (or the first two are swapped): people rarely mistype the first
  letter of a word they know, and candidates that change it are where most wrong corrections came
  from.
- **Guards** (never corrected): a word with a capital (anywhere in English: names; see German in
  2.5), all capitals, a digit, an underscore, a dot inside, an at sign, a slash, `camelCase`, an
  apostrophe of either kind, a letter outside the dictionary's own alphabet (`ryū`, `sådan`) or
  from another script; a field that says no (section 4); the user's learned words and the words
  they have restored (3.3).
- **Never into a word on a block list** (slurs, obscenities): the measurement corrected "ikke"
  into a slur and "rapini" and "raphe" into sexual-violence words. The dictionary has them, so
  nothing else stops it.

### 2.3 How it was measured

A throwaway program (kept outside the tracked tree) using the same `spellbook` 0.4.2 and the
same dictionaries as LibreOffice's set on our image (`en_US`, `de_DE_frami`; British `en_GB` only
to count British spellings apart), run in a build machine.

- **Real misspellings with their intended words** (used locally, not shipped): Roger Mitton's
  files from Birkbeck, University of London: `aspell` (531 misspellings of 450 words, common
  misspellings), `wikipedia` (2,455 of 1,922, from Wikipedia's list of common misspellings),
  `holbrook` (1,791 of 1,200, from children's writing); no license is stated on them (the
  Wikipedia list itself is CC BY-SA). German: the pairs of German Wikipedia's "Liste von
  Tippfehlern", 1,187 typos (CC BY-SA). A typo with several intended words counts as right for
  any of them. The large Birkbeck file (35,250 pairs, 30,497 typos the dictionary rejects; gathered from
  the writing of schoolchildren, students and adult learners) is reported apart, below.
- **Typing slips**, synthetic: 5,000 words drawn from running news text (so common words come up
  as often as they are typed), each with one slip: a neighboring key instead of the right one, a
  neighboring key added, a letter dropped, or two letters swapped, a quarter each; slips that
  made another real word (467 in English, 338 in German) were dropped, since no checker sees
  those. These lists are what autocorrect is for; the real lists above are mostly spelling
  mistakes of people who did not know the word, which are harder.
- **Ordinary correct text**, for the number that matters most (words wrongly changed): the
  Leipzig Corpora Collection's samples of 30,000 sentences each: English news (2023, 582,763
  words), English web text (2018, 523,474 words), English Wikipedia (2016, 609,007 words), German
  news (2023) and German Wikipedia (2021). Each sentence's first word counts as at the start of
  a sentence.
- **Frequency list**: FrequencyWords (subtitles of OpenSubtitles, 2018), whose content is CC BY-SA:
  fine to measure with, copyleft to ship (section 6).

### 2.4 Results in English

The rules, from the most eager to the most careful (all within the guards above except where
named):

| | Rule |
| --- | --- |
| A | The checker's first suggestion, always |
| B | The first suggestion, if one edit away |
| C | The only dictionary word one edit away (no frequency list) |
| E | The most frequent one-edit word, 10 times the next, in the top 50,000 |
| H | E, keeping the first letter, the typed word not in the top 50,000 |
| M | H with 30 times and the top 20,000, never a word with a capital |
| **P** | **M, the typed word not in the top 300,000 (recommended)** |
| O | Like M, but only keyboard slips (neighboring keys) and not keeping the first letter |

Misspellings the dictionary rejects: corrected right, corrected **wrong**, left alone
(precision is right out of all corrections made):

| Rule | Slips (3,295) | Wikipedia's list (2,203) | Aspell (500) | Children (1,014) |
| --- | --- | --- | --- | --- |
| A | 2,312 / **983** / 0 (70.2%) | 1,884 / **319** / 0 (85.5%) | 288 / **212** / 0 (57.6%) | 289 / **725** / 0 (28.5%) |
| B | 2,312 / **732** / 251 (76.0%) | 1,655 / **221** / 327 (88.2%) | 191 / **124** / 185 (60.6%) | 252 / **523** / 239 (32.5%) |
| C | 1,617 / **0** / 1,678 (100%) | 1,309 / **30** / 864 (97.8%) | 144 / **25** / 331 (85.2%) | 126 / **68** / 820 (64.9%) |
| E | 2,355 / **59** / 881 (97.6%) | 1,383 / **68** / 752 (95.3%) | 166 / **47** / 287 (77.9%) | 240 / **162** / 612 (59.7%) |
| H | 2,135 / **121** / 1,039 (94.6%) | 1,397 / **53** / 753 (96.3%) | 158 / **42** / 300 (79.0%) | 248 / **140** / 626 (63.9%) |
| M | 1,850 / **71** / 1,374 (96.3%) | 1,010 / **20** / 1,173 (98.1%) | 122 / **29** / 349 (80.8%) | 185 / **86** / 743 (68.3%) |
| **P** | **1,685 / 47 / 1,563 (97.3%)** | **691 / 13 / 1,499 (98.2%)** | **76 / 21 / 403 (78.4%)** | **124 / 59 / 831 (67.8%)** |
| O | 2,435 / **9** / 851 (99.6%)\* | 818 / **34** / 1,351 (96.0%) | 98 / **23** / 379 (81.0%) | 158 / **114** / 742 (58.1%) |

The large Birkbeck file is the hardest: spelling mistakes of people who do not know the word.
There the checker's first suggestion is right for 39%;
rule M corrects 18% of these typos, 75.2% of those right; P 15%, 75.1% right. This is the case
the rule is built to leave to the red mark and the menu, and why an autocorrect that tried
harder would be wrong a quarter of the time or worse.

\* The synthetic slips were made with the same keyboard model rule O uses, so O's slip column
flatters it; on the real lists it does no better than M. C is 100% on slips by construction (the
intended word is always one edit away), and its wrong changes on correct text (below) rule it out.

Words of correct text changed, per 10,000 words. "Other" leaves out British spellings changed to
American ones under the American dictionary (organisers to organizers), which a British user with
the British dictionary would not see:

| Rule | News: all / other | Web: all / other | Wikipedia: all / other |
| --- | --- | --- | --- |
| A | 83.6 / 40.7 | 74.6 / 42.4 | 131.5 / 60.5 |
| B | 57.1 / 22.9 | 48.8 / 26.2 | 71.6 / 28.2 |
| C | 22.4 / 4.9 | 15.0 / 6.9 | 26.3 / 6.8 |
| E | 26.8 / 7.7 | 19.0 / 9.6 | 29.0 / 9.4 |
| H | 8.9 / 5.1 | 9.5 / 6.5 | 13.2 / 7.3 |
| M | 1.7 / 0.9 | 3.8 / 3.1 | 4.6 / 2.6 |
| **P** | **0.5 / 0.4** | **1.6 / 1.5** | **2.2 / 1.5** |
| O | 1.4 / 0.9 | 2.8 / 2.2 | 2.4 / 1.5 |

The "other" changes are not all wrong: these texts have typos of their own ("othr", "sudents",
"recources", "mornign", "databse"), and fixing them is the point. Every change rule P made was read
by hand:

| Text (words) | Changes by P | British to American | Real typos fixed | **Correct words wrongly changed** | **Per 10,000 words** |
| --- | --- | --- | --- | --- | --- |
| News (582,763) | 30 | 4 | about 15 | about 11 (stylers, outlot, opex, forex, concreter, rosés, sådan …) | **about 0.2** |
| Web (523,474) | 84 | 8 | about 48 | about 28 (schemas, codecs, renderer, downloader, daycares, two words with a curly apostrophe, two brand names, a vegetable into a sexual-violence word …) | **about 0.5** |
| Wikipedia (609,007) | 136 | 42 | about 14 | about 80 (gzip, qubit, moduli, habitus, dæmons, ryū, Latin and old spellings …) | **about 1.3** |

Wikipedia is the hard case: specialist vocabulary the dictionary and a subtitle-based list do
not know. About a quarter of its wrong changes (accented letters, apostrophes) are caught by the
guards of 2.2, which this run did not yet apply. In a user's own writing, a specialist word they
restore once is not corrected again (3.3).

**Reading:** with rule P, a person typing ordinary English would see about **one wrong correction
in 20,000 to 50,000 words** of news-like or web-like prose, and about one in 8,000 words of
encyclopedic prose; it fixes about half of their typing slips (97% of its corrections right) and
leaves most real spelling mistakes to the red mark and the menu. Rule M fixes more (56% of slips)
at roughly twice to three times the wrong changes. The step from M to P is the size of the list
of known words that protects a typed word: 50,000 against 300,000.

### 2.5 German

German is a compounding language, and every noun has a capital. The same rules, with the German
dictionary and a German frequency list:

| Rule | Slips (3,119) | Wikipedia's typo list (1,167) | News text: changes per 10,000 words |
| --- | --- | --- | --- |
| A | 2,309 / **810** / 0 (74.0%) | 977 / **190** / 0 (83.7%) | 64.8 |
| J (= M with capitals allowed) | 1,680 / **84** / 1,355 (95.2%) | 400 / **17** / 750 (95.9%) | 3.8 |
| M | 1,680 / **84** / 1,355 (95.2%) | 186 / **14** / 967 (93.0%) | 2.3 |
| **P** | **1,582 / 49 / 1,488 (97.0%)** | **137 / 9 / 1,021 (93.8%)** | **1.3** |

(The synthetic slips are of lowercase words only, so they do not show the capital rule's cost.)

- **Capitals.** "Never a word with a capital" costs German its nouns: on the typo list, rule P
  corrects 12% of typos against J's 34%, because most German typos are in nouns. Allowing
  capitals brings back names at the start of a sentence (Nadal to Nadel, Strache to Sprache,
  Messi to Messe in the news run). A German rule needs a way to tell a name from a noun (a list of
  names, or the words already in the document), or it leaves nouns alone. The proposal starts
  with the safe choice (nouns left alone) and says so.
- **Read by hand,** rule P's 60 changes in German news (451,733 words): about 17 real typos fixed
  (kanpp, dartstellen, aufgund, einsgesetzt); about 25 are words of Luxembourgish, Dutch
  or dialect sentences the sample contains (vun, onder, voorstellen, kasséiert); about 18 are
  German words wrongly changed (queere, gendert, heurige, geklüngelt, flexen, Swiss "ss"
  spellings): **about 0.4 per 10,000 words** for German prose, about 1 when the other languages
  are counted. Text in another language is the case that language detection per paragraph, in
  our own engine, would solve (D211); until then, the user's languages decide.
- **Compounds** are mostly left alone by construction: a misspelled compound is rarely one edit
  from a word the frequency list ranks in its top 20,000.
- **German Wikipedia** (440,917 words): rule A changed 113 words per 10,000, J 5.7, M 3.0, P 1.0.
  Read by hand, P's 44 changes are almost all wrong, and almost all are not German: quotations in
  Latin, Dutch or Italian (`andrà`, `dorp`, `gouden`), old spellings (`gethan`, `nothwendig`),
  dialect with apostrophes (`leb’n`, `soll’n`). About a third carry an accented letter or an
  apostrophe that the guards of 2.2 now refuse; what is left is about 0.6 per 10,000 words.

### 2.6 What was not measured

- **Real keyboard typing.** The real lists are mostly spelling mistakes, the slips synthetic. No
  public list of real keystroke slips with a license fit to use was found in time (the GitHub
  Typo Corpus has no single license and its download address no longer answers).
- **The guards added after the run** (apostrophes, letters outside the alphabet, other scripts,
  the block list): counted by hand above, not rerun.
- **A frequency list we could ship.** The numbers use a CC BY-SA list. A permissive one (section
  6) must be measured again before shipping; the rule's thresholds may move.
- **Context.** The rule looks at one word. Real-word errors ("form" for "from") and words that
  depend on their neighbors are out of reach of any rule of this kind.
- **Speed.** The program built about 60 candidates a letter per word and checked each; it was not
  timed per word. On a word's end this is a few hundred dictionary lookups, expected well under a
  millisecond, to be measured in stage 2.
- **Apple's rule on macOS**: not measurable from here (section 5).

### 2.7 The common misspellings in print (measured 2026-12-21)

The shipped rule leaves alone every word the list knows (its top 300,000), which keeps names,
brands and slang. It also keeps the misspellings frequent in print: `teh`, `thier`, `beleive`,
`goverment`, `untill`, `adress`, `begining` and `recieve` are all in the list's 300,000. An
autocorrect that leaves `teh` reads as broken, so variants that lift that protection were
measured on the same bench and inputs (the stage-1 program, its dictionaries, the ratio of 30, the
edits the rule allows). In each, the protection is lifted only when the dictionary rejects the
word and the word is outside the top 20,000.

- **A-N**: the correction must be among the N most frequent words (N = 1,000, 5,000, 20,000).
- **A-1000-T2**: A-1000, but only when the correction swaps two neighbouring letters, drops one
  of a doubled pair, or doubles a letter.
- **B-f**: a frozen list of known forms one edit from a top-5,000 word, with a count under 1/f of
  that word's (15,608 English and 3,867 German forms at f = 1/1,000; not reviewable as drawn:
  names, fragments of two letters, old spellings).

Wrong changes are per 10,000 words of correct text; "slips" is the share of rejected synthetic
slips corrected, then the share of corrections that are right.

| English | Slips | News | Web | Wikipedia | Tatoeba | Our docs |
| --- | --- | --- | --- | --- | --- | --- |
| Shipped | 51.9% / 98.1% | 0.41 | 1.47 | 0.65 | 0.22 | 4.25 |
| A-1000-T2 | 53.0% / 98.0% | 0.42 | 1.55 | 0.70 | 0.22 | 4.25 |
| A-1000 | 57.6% / 97.4% | 0.87 | 2.36 | 1.54 | 0.41 | 5.67 |
| A-5000 | 57.7% / 97.2% | 1.58 | 3.14 | 2.41 | 0.52 | 11.46 |
| A-20000 | 57.8% / 97.0% | 4.52 | 5.18 | 5.94 | 1.24 | 19.76 |
| B-1000 | 57.6% / 97.5% | 0.73 | 2.29 | 1.43 | 0.34 | 5.12 |

| German | Slips | News | Wikipedia | Tatoeba |
| --- | --- | --- | --- | --- |
| Shipped | 52.2% / 98.1% | 0.74 | 0.34 | 0.50 |
| A-1000-T2 | 53.1% / 98.1% | 0.87 | 0.43 | 0.52 |
| A-1000 | 56.9% / 96.8% | 2.18 | 1.28 | 0.98 |
| A-5000 | 57.1% / 96.6% | 2.40 | 1.62 | 1.12 |
| A-20000 | 57.1% / 96.4% | 2.66 | 1.95 | 1.25 |
| B-1000 | 56.7% / 97.0% | 1.63 | 1.01 | 0.86 |

Which of the common misspellings each corrects:

- **Shipped**: `definately` only.
- **A-1000-T2**: also `teh`, `thier`, `beleive`, `untill`, `adress`, `begining`.
- **A-1000** and **B-1000**: those and `goverment` (a dropped `n`, which is not a doubling).
- **A-5000**: those and `seperate`, `occured` (their words rank above 1,000).
- **None**: `recieve` (`receive` is only 10.7 times as frequent as `relieve`, under the ratio)
  and `wich` (`with` is only 2.4 times `which`: ambiguous, and rightly left alone).

What each costs, as the most frequent wrong changes it adds over the shipped rule:

- **A-1000** (232 in English, 137 in German, over all the correct texts): `wifi` to `wife`,
  `perf` to `per`, `olo` to `old`, `musl` to `must`, `util` to `until`, `txt` to `text`,
  `thats` to `that`; in German dialect forms, old spellings with ß (`ißt` to `ist`) and
  contractions (`gibts` to `gibt`). Words a person at a computer types on purpose.
- **A-5000** turns `renderer` into `rendered` 264 times in our own docs; **A-20000** also
  `backend` into `backed` 139 times, and British spellings into American ones (`colourful`,
  `optimised`). Both are ruled out by our own docs.
- **A-1000-T2** (8 in English, 11 in German): four single English occurrences (`pervious`,
  `bene`, `homme`, `ordre`; the other four were real typos in the "correct" text), and in German
  `voor` to `vor` and `weisse` to `weise` (the Swiss spelling of `weiße`, which the German
  dictionary rejects).

**Chosen: A-1000-T2** (the owner, 2026-12-23, T343: "Correcting wifi into wife is never
acceptable. So I wouldn't do common typos. Common slips sure."). It is the rule's one form: "Shipped"
in the tables above is the rule as it was until then, and A-1000 is not built. The crate's floors
hold its figures (`tests/floors.rs`), with the words the choice was made on. The bench program for
these runs was not committed.

The owner also asked for a correction that understands the sentence, not only the word ("Ideally we
would have an AI model so that we can understand context and correct with the sentence and not at
the word level."): that is a task of its own (T648), after this one.

## 3. The interaction

### 3.1 What the major systems do

From their documentation and, where the documentation is silent, their published source code;
what could not be found is said.

| System | When | How it is shown | How it is taken back | Is a restored word learned? |
| --- | --- | --- | --- | --- |
| macOS (AppKit, and WebKit on it) | When the word ends; a pending correction is applied before the next character is typed | "An automatically corrected word is briefly indicated by a solid underline" (Mac User Guide). With the caret at the end of a corrected word, a bubble shows the original after about 300 ms (WebKit) | Undo; the bubble; Control-click, "Change Back to …"; with VoiceOver, Down Arrow then Return | The reverted range is not corrected again in that document; a deleted correction is not reapplied at that spot (WebKit). Apps may report the response (`recordResponse:…`, "accepted, rejected, reverted …") so the checker "can learn"; Apple does not say how |
| iOS | As the user types (the keyboard) | Since iOS 17 a corrected word is underlined for a while; tapping it shows the original | Tap the underlined word | Users report a rejected correction is saved, sometimes only after several (not documented) |
| Android (Gboard, SwiftKey) | The keyboard app decides; a field opts in (`TYPE_TEXT_FLAG_AUTO_CORRECT`) | Gboard (late 2025): a corrected word is highlighted; a tap offers the original | Both keyboards have a setting, "Undo autocorrect on backspace" | Not documented |
| ChromeOS | On both keyboards, per layout; on by default only for the on-screen one | The corrected range is underlined; an undo window appears when the caret is inside it | Up Arrow or Tab to the window's Undo, then Return; Escape hides it. The correction counts as accepted after three more characters | No: rejections are only counted |
| Windows | A setting, "Autocorrect misspelled words" (sources disagree whether it covers hardware keyboards) | Not documented | Not documented | Not documented |
| GNOME, KDE | No system autocorrect found (GNOME's libspelling and KDE's Sonnet mark and suggest only; KMail has its own replacement table) | | | |
| LibreOffice | A replacement table, "While Typing" | None | "To quickly undo an automatic correction … press Ctrl+Z" | Only for capitalization rules (AutoInclude) |
| Browsers | Only where the OS corrects (mainly macOS); `autocorrect` is now a standard HTML attribute, on by default, always off for `password`, `email` and `url` inputs | | | |

Accessibility: iOS speaks autocorrections when "Speak Auto-text" is on; ChromeOS announces its
undo window with the original and corrected text and announces its Undo button; for macOS,
TalkBack and Narrator no announcement of a correction is documented.

Every system found corrects when a word ends (a space, punctuation, Return), never in the middle
of one; no system documents a correction inside an input method's composition.

### 3.2 The options

Common to all three: a word is corrected when it ends (a space, Return, or `. , ! ? ; : ) ] }`
and closing quotes), never mid-word, never while an input method's composition is open, never in
a secure field, a code block or a code mark, never with several carets; Undo restores what was
typed as one step (the edit model already does this, 1.3); the field's menu over a corrected word
offers "Change Back to “teh”"; a correction is announced to assistive technology (3.4).

**Option 1: the Mac's way, plus Backspace (recommended).**

- The corrected word gets a thin underline in the accent color, drawn at once (no entrance
  animation), which goes when the caret leaves the word's end or after three more characters (as
  ChromeOS), so it is not left on the text.
- With the caret right after a corrected word (after Backspace, or by clicking there), a small
  bubble under the word shows what was typed; pressing it restores the typed word. It never takes
  focus, Escape hides it, typing goes on as if it were not there, and it does not appear on hover:
  it follows the caret only.
- **Backspace right after a correction** (no key in between) restores what was typed instead of
  deleting the space: "teh␣" became "the␣"; Backspace gives "teh␣"; a second Backspace deletes the
  space. This is Gboard's and SwiftKey's setting, not the Mac's (on the Mac, Backspace deletes the
  space and the bubble appears). It is the fastest way back from the keyboard, and the one users
  of phones expect. It is a point for the owner (choice c).
- A word the user restores is never corrected again for that user, in any field (3.3).

Pros: every way back that people know (Undo, Backspace, the bubble, the menu); the correction is
seen once, then gone; follows the classic Mac (D63) in what it shows. Cons: the bubble is a new
small overlay to design and to make accessible (stage 4, about a week).

**Option 2: minimal.** The same correction, mark, Undo, Backspace and menu item; no bubble.

Pros: less to build and to show (no overlay). Cons: a correction noticed later can only be taken
back by the menu or by retyping; the Mac's way back by the caret is missing.

**Option 3: propose, do not replace.** The correction is shown beside the word (a gray hint or a
bubble) and the user accepts it with a key.

Not recommended: it is not autocorrect (nothing happens unless the user acts), every key to
accept is already taken in a field (Tab moves focus, Return submits or breaks the line), and it
asks for attention on every misspelling.

### 3.3 Learning

- A word the user restores (by Backspace, Undo right after, the bubble or the menu) is **never
  corrected again for that user**: it is added to a per-user "do not correct" list, kept on disk,
  shared by all apps. Restoring is a deliberate act; correcting the same word again would be the
  most annoying thing autocorrect can do.
- It is **not** added to the dictionary: the user may have restored it because the correction was
  wrong but the word is still misspelled, so it stays marked and Learn Spelling stays in the menu.
- Learn Spelling must then also persist on Linux, which it does not today (1.2): the same per-user
  store holds learned words. On macOS the system keeps them (`learnWord:`).
- Within one field, a word the user retypes in the same place after deleting a correction is not
  corrected again (WebKit's rule), even before the list is saved.

### 3.4 Accessibility

- Each correction is announced politely: "the, corrected from teh" (in the user's language, from
  the framework's strings). A screen reader's typing echo says "teh" as it is typed; without an
  announcement its user cannot know the text changed. This is the one place this proposal goes
  past the Mac, where no announcement is documented; iOS and ChromeOS do announce.
- The bubble is exposed as a popup with one button, "Change back to “teh”", reachable while it is
  shown; its appearance is announced as ChromeOS does.
- The field's text in the accessibility tree is the corrected text at once; the misspelled-run
  flag the renderer already sets keeps working for words left alone.

### 3.5 The owner's standing rules, checked

- Nothing changes on hover: the bubble follows the caret only.
- No entrance animation: the mark and the bubble appear without one.
- No trap: the bubble never takes focus, Escape hides it, and any typing goes on.
- American spelling: in every name a developer writes (section 4).

## 4. The developer's side

### 4.1 The prop

Today no field has a spelling prop. Fields name their booleans as predicates (`isSecure`,
`isClearable`, `shouldAutoFocus`, `shouldReturnSubmit`), and `component-style.md` says an absent
boolean reads as false. A spelling switch is on by default in some fields and off in others, so a
boolean would need a negative name (`isSpellingUnchecked`) to keep "absent means false". Hence a
union, one prop for both marking and correcting:

```tsx
export interface TextAreaProps {
  // …
  /** What the field does with misspelled words: nothing, mark them, or also correct a slip
   *  when the correction is near certain. Each field has its own default (below). */
  readonly spelling?: "off" | "check" | "correct";
}
```

- `"check"` marks misspelled words and offers suggestions in the menu; `"correct"` also corrects
  (and implies `"check"`).
- The same name in the Rust interface (`spelling: Spelling::Correct`) and in the core's props
  (`kit_core::props::Spelling`), so nothing names the renderer. The backend maps it to the
  renderer's `spellcheck(true)` and to the correction hook.
- Alternatives considered: `isAutocorrected` (an adjective-like participle, and default-on), two
  booleans `shouldCheckSpelling` and `shouldCorrectSpelling` (two props that only make sense
  together, one of them default-on). HTML's attributes (`spellcheck`, `autocorrect`) are two
  switches with the same problem.

### 4.2 Defaults per field

| Field | Default | Why |
| --- | --- | --- |
| `TextArea` (prose: a message, a note, a description) | `"correct"` | Prose is where slips happen and where the rule is measured |
| `TextInput` | `"check"` | A one-line field often holds a name, an address, a user name, a code or a title; an app whose one-line field is prose (a subject line) asks for `"correct"` |
| `TextInput` with `isSecure` | always `"off"`, whatever is passed | Never check or correct a password (the renderer already refuses) |
| `SearchField` | `"off"` | Queries are names and fragments; a correction changes what is searched |
| A code view, a terminal | `"off"` | Not prose |

Email, URL and user-name fields are `TextInput`s today; their callers pass `"off"`. If one-line
fields later gain a content kind (as HTML's `inputmode` and `autocomplete`), the default follows
it, the way browsers turn `autocorrect` off for `email` and `url`.

### 4.3 The user's setting

- One system-wide switch, "Correct spelling automatically", in Settings (later, with the
  Keyboard or Text section), on by default as on the Mac; and "Check spelling while typing". The
  framework reads them: with correction off, `"correct"` acts as `"check"`; with checking off,
  both act as `"off"`. A field can lower what the user allows, never raise it.
- Until Settings has it, the default (on) holds, and the Edit menu's Spelling and Grammar submenu
  gains "Correct Spelling Automatically" beside "Check Spelling While Typing", as on the Mac.
- On macOS the framework reads the system's own switch (`isAutomaticSpellingCorrectionEnabled`)
  instead (section 5).
- The per-user "do not correct" list and the learned words (3.3) live with the user's settings
  on our OS (where exactly belongs to the Settings work; a file under the user's data folder is
  enough to start).

## 5. macOS: Apple's or ours

Precedent: for cursors the owner decided that ours are for our own desktop, and "On other
platforms we'll follow that platform's cursors" (D83). For text, D53 asks that on macOS text use
the platform's own controls "so that operating-system features that look for text fields work",
and D74 keeps our look on macOS with the platform's text input underneath.

**(a) Apple's on macOS, ours on our OS and elsewhere.**

- How: at the end of a word, the same hook as ours asks `NSSpellChecker` for
  `correctionForWordRange:inString:language:inSpellDocumentWithTag:` (Apple's single proposed
  correction), shows Apple's own indicator (`showCorrectionIndicatorOfType:…`, the default and
  reversion bubbles) over our view, reports what the user did (`recordResponse:…`), and follows
  `isAutomaticSpellingCorrectionEnabled`. The fuller way is to implement `NSTextCheckingClient` on
  the renderer's view and let `NSTextCheckingController` run everything (spec 12, section 2); it
  is more work in the fork and not needed for this.
- Pros: Mac users get what every other Mac app does, with their own switch, their learned words,
  their languages detected per text, and Apple's model, which learns from their responses. No
  dictionary or frequency list ships inside apps on macOS. It is D83's rule and D53's spirit.
- Cons: two behaviors to test; Apple's rule cannot be measured or tuned by us (its precision is
  not published); the bubble on macOS is Apple's look, not ours (which is right for macOS, D74
  keeps the platform's text input underneath); `correctionForWordRange` is synchronous, so the
  call must be timed (it goes to AppKit's spelling service; if it is slow at the end of a word, it
  moves to the asynchronous request with the correction type).

**(b) Ours everywhere.**

- Pros: one behavior and one rule, measured; one code path to test.
- Cons: on macOS it ignores the user's "Correct spelling automatically" switch and learned words
  unless we read them, behaves unlike every other Mac app, and needs dictionaries and frequency
  lists shipped inside each app (or the framework's package) on macOS: about 0.5 MB for American
  English but 4.4 MB for German, whose dictionary is GPL (a distribution of copyleft data inside
  an app, which is the owner's call, D211), and languages chosen by us rather than detected.

**(c) The platform's where it has one, ours as the fallback.**

- In practice the same as (a) for macOS. It also says what to do on Windows (whose spelling API
  has an autocorrect list, `CORRECTIVE_ACTION_REPLACE`, and whose setting for hardware keyboards is
  not documented) and on Linux desktops that are not ours (none has a system autocorrect: ours).
- Pros and cons: those of (a), with a rule for each future platform instead of a list.

**Recommendation: (c)**, which on macOS is (a): Apple's correction, Apple's bubble and the user's
switch on macOS; ours on our OS, on other Linux desktops, and on Windows until Windows is looked
at. The confidence rule of section 2 is then ours on our OS only, where we own the whole stack.

## 6. Data and licenses

> Measured since (T343, [autocorrect-data.md](autocorrect-data.md)): Google Books Ngram (CC BY 3.0)
> is not worse than the CC BY-SA list measured here; Leipzig's terms still cannot be read.

What the rule needs beyond the dictionaries, per language:

| Data | Why | Size per language | Where it can come from |
| --- | --- | --- | --- |
| A frequency list: the top 20,000 words with a count or a frequency class | Which candidate stands out, and whether it is common | about 150 KB of words, 75 KB compressed (English; German about the same), plus one byte a word for the class | See below |
| A list of known words: the top 300,000 | The ceiling on how plausible the typed word is | about 2.5 MB (English) to 3.2 MB (German), 1.4 to 1.5 MB compressed; a membership filter would be smaller | The same source |
| A block list: words never corrected into | Slurs and obscenities | a few KB | LDNOOBW's "List of Dirty, Naughty, Obscene, and Otherwise Bad Words": CC BY 4.0, English and German among 27 languages (to be reviewed: it is a crude list) |
| Keyboard adjacency | Only for a keyboard-weighted rule (O), not for the recommended one | none shipped | From the active layout at run time (xkeyboard-config, MIT-style); on macOS, Apple's |

Frequency sources and their licenses:

| Source | License | Fit for an MIT project to ship |
| --- | --- | --- |
| FrequencyWords (OpenSubtitles), used for the measurement | Content CC BY-SA 4.0 (code MIT) | Copyleft: the owner's call (D122, D211) |
| wordfreq | Data CC BY-SA 4.0 (code Apache-2.0); frozen in 2021 | Copyleft |
| Google Books Ngram | CC BY 3.0 | Yes, with credit; books, so newer and informal words are thin |
| Leipzig Corpora Collection (news, web, Wikipedia samples by year, with word lists and counts) | Reported as CC BY 4.0 for the downloadable corpora; the terms page could not be read (it sits behind a bot check), so this is **not confirmed** | Yes if CC BY holds; a larger sample than the 30,000 sentences used here is needed for a 300,000-word list |
| Norvig's `count_1w.txt` | No license for the data; derived from Google's Web 1T corpus, sold by the LDC | No |
| SUBTLEX-US, SUBTLEX-DE | Mixed: "free for educational purposes", or CC BY-NC-ND | No |

So the plan proposes Leipzig's lists (after the license is confirmed by reading its terms
directly) or Google Books Ngram, measured again with the same program before shipping; a CC BY-SA
list is the fallback only if the owner accepts it.

The dictionaries themselves are unchanged by this: on our OS they are those of the image (D211
left their licenses open); American English is SCOWL's permissive license, German `de_DE_frami`
is GPL 2 or 3.

The typo lists and texts used to measure are not shipped and not committed: Mitton's files (no
license stated), German Wikipedia's typo list (CC BY-SA), Leipzig's samples, FrequencyWords
(CC BY-SA). They are needed again only to rerun the measurement, which stage 2 turns into a test
over data fetched at test time.

## 7. Effort and order

Estimates are for one agent, in working days, with the checks written first. "Fork" means a
commit on our fork of the renderer (`kit/patches/rune/README.md`).

| Stage | What | Where | Estimate | Checked by |
| --- | --- | --- | --- | --- |
| 1 | Spell checking on in our fields: the `spelling` prop with its defaults, the core prop, the backend's `spellcheck(true)`; secure fields never | ours | 1 to 2 | A behavior check: a misspelled word in a `TextArea` is flagged in the accessibility tree, not in a secure field or a `SearchField` |
| 2 | The rule: `correction(word) -> Option<String>`, the one-edit candidates, the frequency lists and their loader, the guards, a never-into list; the measurement program kept as its test, with the numbers of section 2 as floors | ours (`kit/crates/autocorrect`), and one function in the fork (`rune-spell`'s `accepted_in`: does the loaded dictionary of a language accept these words). **Changed on 2026-12-21** (T343, the kit coordinator): it was the fork. Reasons: the rule is pure and needs nothing of the renderer but a dictionary's yes or no; in our code it is tested by our own unit job (the renderer's tests are never compiled); the fork is mid-port (T042), and one small function whose context is common to both of its branches is carried more easily than a rule; and it is the shape our own spell engine (D211) will want. | 3 to 4 | Unit tests of the rule's mechanics and of the shipped lists on every run; the floors (slips corrected, corrections right, changes per 10,000 words of correct text) with real dictionaries in a job of their own (`kit/crates/autocorrect/README.md`) |
| 3 | The field: a correction source handed to the edit model's substitution step, its own undo step, Backspace right after restores, not again in place, never in a composition, secure field, code or with several carets | fork (`rune-edit`), ours (the hook) | 3 to 4 | Behavior checks typing through the real input path: "teh␣" gives "the␣"; Undo and Backspace give "teh␣"; a composition, a secure field, a code mark are left alone |
| 4 | The mark, the bubble, the menu's Change Back, the announcement | ours (the bubble is our component), fork (the menu item, the mark's span) | 4 to 6, with a design round with the owner first | Pictures of the mark and the bubble; a behavior check of the announcement (`Tx` records announcements in tests) and of the bubble's button |
| 5 | Persistence and the setting: per-user learned words (Linux has none today), the "do not correct" list, the switches read from Settings, the Edit menu item | ours, Settings | 3 to 5, after Settings has a home for them | Behavior checks: a restored word is not corrected after a restart of the app |
| 6 | macOS: Apple's correction, indicator and responses, the system switch | fork (`rune-spell/macos.rs`) | 4 to 6 | In the macOS test machine: Apple's correction applied and reverted, the switch followed. Not checkable in our Linux behavior suite |

About 18 to 27 days in all. Stages 1 to 3 give a working autocorrect on our OS (with Undo and
Backspace); 4 makes it visible and takes the bubble; 5 makes learning last; 6 is macOS.

**What waits for our own spell engine (D211), and what does not.** Everything above works on
`spellbook` unchanged: the rule uses only `check` (is a word right) on candidates it builds
itself, plus a frequency list; `suggest` stays for the menu. An engine of our own would let the
rule move inside it (a candidate's probability from the edit's kind and the word's frequency in
one pass, the "high quality" signal that `spellbook` keeps private), detect the language per
paragraph so the right dictionary decides, and handle German compounds better. None of that is
needed to start, and the measurements of section 2 would carry over as its tests.

## 8. The owner's choices

Put to the owner on T314 as one question with lettered points:

- **(a) The rule on our OS.** P, careful (recommended: about one wrong correction in 20,000 to
  50,000 words of everyday prose, half of typing slips fixed); or M, bolder (about 56% of slips
  fixed, two to three times the wrong corrections); or no autocorrect for now, spell marks only.
- **(b) macOS.** Apple's correction, bubble and switch (recommended, as for cursors); or ours
  everywhere.
- **(c) Taking a correction back.** Option 1 with Backspace right after restoring what was typed
  (recommended); Option 1 with the Mac's own Backspace (deletes the space, then the bubble); or
  Option 2, no bubble.
- **(d) The frequency data.** A permissive source, confirmed and measured again before shipping
  (recommended); or accept the CC BY-SA list measured here.
- **(e) The prop.** `spelling: "off" | "check" | "correct"` with the defaults of 4.2
  (recommended), or two booleans.

Whatever the answers, stage 1 (spell checking on in our fields, with `spelling`) is worth doing
first: today no field marks a misspelled word.
