# Hyphens: a word longer than its line

**State: partly built** (T958). A line that ends at a soft hyphen draws it. Patterns are open:
whether we take them, and for which languages, is the owner's (Q153).

Task T958, its first page. A word that is longer than its line is cut between two letters today,
with no hyphen. In a pane 220 points wide the German title "Keine Wiederherstellungspunkte" ends
in "…pu" and "nkte"; it should read "Wiederherstellungs-" and "punkte".

Where a word may be cut depends on its language. This page says which data exists for that, under
which licenses and of what size, what each way would cost, and what helps without any data.

The first step (section 5) is a patch for the renderer
(`patches/rune/soft-hyphen-drawn.patch`), in our pin; its point 5 is done for balanced text only, since
justified text ends its lines at spaces. Everything about patterns is research: no pattern file was
downloaded, and names, sizes and licenses were read on the projects' own pages on 2026-12-23. Which
languages we ship is not decided (Q153), so the eighteen in section 3 are an assumption. Section 1
is what was drawn before the patch.

## Short answer

- **The smallest first step needs no data: draw the hyphen at a soft hyphen.** A soft hyphen
  (U+00AD) is an invisible character that marks where a word may be cut. The renderer already
  breaks the line there today; only the hyphen is missing. A translator, or an agent that
  translates, places the mark in the few long words that need it.
- **That step has a second half.** The first text with a soft hyphen makes the app open dozens of
  the system's font files, because our interface font has no glyph for it. This is to be repaired in
  the same change.
- **It does not help buttons.** Our buttons keep their label on one line and end it with "…". The
  step helps text that wraps: empty states, dialogs, tooltips, the labels of checkboxes, radio
  buttons and switches.
- **It covers our own words only**, not text people write or receive. That needs patterns.
- **If we take patterns, the best candidate is `hypher`**, a Rust library under MIT or Apache-2.0
  with the patterns of 48 languages inside. All 48 add 1.1 MiB; German adds 201 KiB, Finnish
  636 bytes. Each language's patterns keep a license of their own: permissive for eleven of the
  eighteen languages in section 3, by its notice.
- **Recommended:** the first step now, and no patterns until a second language is really shipped.

## 1. What we have today

Drawn by our own renderer at its present pin, in the title style, 220 points wide (hosted job
`gh-51416989967`, arm64):

| Text | Lines drawn |
| --- | --- |
| "Keine Wiederherstellungspunkte", as it is | Keine / Wiederherstellungspu / nkte |
| one soft hyphen, before "punkte" | Keine / Wiederherstellungs / punkte |
| a soft hyphen between all syllables | Keine Wiederherstel / lungspunkte |
| a written hyphen (U+2010) before "punkte" | Keine / Wiederherstellungs- / punkte |
| "Käyttöjärjestelmäpäivitykset", as it is | Käyttöjärjestelmäpäivit / ykset |
| one soft hyphen, before "päivitykset" | Käyttöjärjestelmä / päivitykset |
| a button, "Wiederherstellungspunkte jetzt erstellen", one soft hyphen | Wiederherstellungspunkte jetzt… |

- **The break is right, the hyphen is missing.** The task's text says that a soft hyphen has no
  effect; the picture shows that it chooses the break.
- **A soft hyphen that is not at a line's end changes nothing**: the title on one line is
  309.7 points wide with and without them.
- **It starts a search through the system's fonts.** An app that draws only the title opened none
  of the system's 164 font files without the mark, and 84 with it, in each of three starts. Those
  are the test runner's fonts, not the image's, and the time was not measured. The renderer
  already spares other invisible characters that search (U+200B, U+2066 and U+2069); by reading,
  U+00AD is not among them.
- **No other hyphenation exists in the renderer.** Its justification code names it as "not yet
  ported".
- **The accessible label carries the soft hyphens** as they are in the text. What a screen reader
  says of such a word was not tried.

## 2. What the fonts need

Nothing has to be added. The hyphen drawn is U+2010, or U+002D where the font has no U+2010, from
the font that draws the word.

- **Inter** (upright and italic) has U+002D, U+2010 and U+2011. It has no U+00AD, and needs none.
- **Fira Code** has U+002D and U+00AD, no U+2010: it takes U+002D.
- **Noto, on the image** (713 font files read, 626 of them Noto): Noto Sans and Noto Sans CJK have
  all four. Armenian, Hebrew, Georgian, Devanagari, Arabic and Thai have U+2010 and U+002D.
- **302 of the 626 Noto files have no U+2010**, and many of those no U+002D either: Lao, Javanese,
  Cherokee, ancient scripts, music. There the line is broken without a hyphen, as today.

The Korean and Thai files of T251 were not read for this. Chinese, Japanese, Korean and Thai break
lines without a hyphen.

## 3. The patterns that exist

Nearly every set comes from one place: the patterns made for TeX, a list of letter groups per
language that says where a word may be cut.

| Source | What it is | License of the code | Kept by |
| --- | --- | --- | --- |
| [TeX hyphenation patterns](https://github.com/hyphenation/tex-hyphen) (`hyph-utf8`) | the source of the others, about 80 languages and variants | one license per language | its volunteers; last release 2026-02-21 |
| [`hypher`](https://github.com/typst/hypher) 0.1.8 | Rust, no dependency, 48 languages built into the program, each can be left out | MIT or Apache-2.0 | the makers of Typst; 2026-09-17 |
| [`hyphenation`](https://github.com/tapeinosyne/hyphenation) 0.8 | Rust, about 2.8 MB of data, can be loaded from files | MIT or Apache-2.0 | one author; last change January 2024 |
| [`mapped_hyph`](https://github.com/jfkthame/mapped_hyph) | Rust, used by Firefox, reads compiled files | MIT or Apache-2.0 | its author, for Mozilla; last change July 2024 |
| [`libhyphen`](https://github.com/hunspell/hyphen) | C, used by LibreOffice | GPL 2, LGPL 2.1 or MPL 1.1 | the Hunspell project; active |
| [LibreOffice's dictionaries](https://github.com/LibreOffice/dictionaries) | 50 `hyph_*.dic` files, 6.1 MB | one license per language; of those read, most are LGPL, GPL or MPL | LibreOffice; active |
| macOS | a function of the system, since macOS 10.7 | nothing to ship | Apple |

**The image already carries LibreOffice's set.** freedesktop-sdk's `dictionaries` element installs
it, with the hyphenation files reached through `/usr/share/hyphen`. It has no file for Finnish or Turkish.
Which dictionaries the product image keeps is open (D211).

### By language

Sizes: `hypher` is the data added to the program; LibreOffice is the file.

| Language | TeX patterns: license | In `hypher` | LibreOffice: size and license |
| --- | --- | --- | --- |
| English (US) | a notice of its own: copying and changing allowed if the notice is kept | 26.9 KB | 106 KB, "BSD-style" |
| German | MIT | 206.3 KB | 1.09 MB, LPPL patterns, LGPL changes |
| French | MIT | 7.0 KB | 24 KB, LGPL |
| Spanish | MIT | 13.6 KB | 56 KB, GPL 3, LGPL 3 or MPL 1.1 |
| Italian | MIT | 1.6 KB | 2 KB, LGPL |
| Portuguese | BSD, 3 clauses | 1.1 KB | 1 KB, GPL (Portugal); 11 KB, LGPL 3 and MPL (Brazil) |
| Danish | MIT | 5.8 KB | 6 KB, LGPL |
| Norwegian | a notice of its own, like English | 156.4 KB | 187 KB, GPL |
| Finnish | MIT (the rules taught at school) | 0.6 KB | none |
| Polish | MIT | 15.5 KB | 38 KB, not read |
| Czech | MIT (a newer set than TeX's own, which is GPL) | 40.7 KB | 20 KB, not read |
| Dutch | MIT since 2021; `hypher`'s notice says LPPL 1.3c | 64.3 KB | 117 KB, not read |
| Greek | MIT since 2021; `hypher`'s notice says LPPL 1.3c | 2.0 KB | 3 KB, LGPL |
| Ukrainian | LPPL 1.3c by `hypher`'s notice; MIT in Android's copy | 21.3 KB | 20 KB, GPL 2 |
| Swedish | LPPL 1.3c | 23.6 KB | 103 KB, MPL or LGPL 3 |
| Russian | LPPL 1.3c | 33.3 KB | 35 KB, not read |
| Turkish | LPPL 1.3c | 0.5 KB | none |
| Hungarian | MPL 1.1, GPL 2 or LGPL 2.1 | 353.9 KB | 987 KB, MPL, GPL or LGPL |

- **The first eleven are under permissive terms** in `hypher`'s notice: 475 KB together. All
  eighteen are 974 KB.
- **LPPL** is the LaTeX project's license. It is free, and sets conditions on handing out changed
  copies. Whether we accept it is a question for the owner, as MPL is (Q71 is open in general).
- **The TeX project's web table is out of date.** It says LPPL for German and Italian, where
  `hypher`'s notice says MIT. Before a language is taken, the head of its own file is read.
- **Android ships the same patterns**, and takes Swedish (MPL), Russian (LGPL), Dutch (BSD) and
  Czech from other projects.

## 4. The ways, and what each costs

| Way | Covers | Adds to the product | Work |
| --- | --- | --- | --- |
| **A. Soft hyphens placed by the translator** | our own translated text | nothing | the renderer draws the hyphen; one rule for translators |
| **B. Patterns at build time**: the build puts soft hyphens into our translations | the same text, without relying on the translator | only the marks | A, and a build step with the patterns as a tool |
| **C. `hypher` in the renderer** | all text whose language is known | 0.5 to 1 MB for a set like the one above | A, the library, the language of each text, notices in the credits |
| **D. The image's own files** | the same as C, on our image only | nothing new, if the image keeps them | A, a reader of the files; mostly LGPL, GPL and MPL data; no Finnish |
| **E. The system's function on macOS** | our apps on macOS | nothing | beside C or D, and its breaks may differ from ours |

- **Every way starts with A's change in the renderer**, so that work is never lost.
- **C needs to know the language of a text.** Our interface knows its own. A message, a file name or
  a document does not say its language; browsers hyphenate only text that is marked with one.
- **`hypher` and `mapped_hyph` only cut words; they do not change letters.** A few languages change
  the spelling at a cut (Dutch "geërfde" is cut "ge-" / "erfde"). `libhyphen` and `hyphenation`
  can do it.
- **Patterns cut more often than one would by hand.** In section 1 the syllables were marked by
  hand, as patterns would mark them, and the title is cut after "Wiederherstel", not between its
  two parts. For titles, a mark placed with care reads better.

## 5. The first step

In the renderer (our fork; the coordinator commits there):

1. **Draw the hyphen** when a line ends at a soft hyphen, from the word's own font: U+2010, else
   U+002D, else nothing.
2. **Count its width** when the line is filled. If the hyphen does not fit, that place is not used
   and the one before it is.
3. **Search no font for a soft hyphen**, as for the invisible characters already spared.
4. **Keep it a drawing, not a character:** the text, what is copied and the accessible label stay
   as they are, and the caret and the selection count the hyphen as part of the line's end.
5. **The same in balanced and justified text**, which choose their breaks in other code.

Another Rust text engine, Parley, has the same gap and two open proposals to close it:
[827](https://github.com/linebender/parley/pull/827) (368 lines added, tests included) and
[999](https://github.com/linebender/parley/pull/999) (267). Both are good lists of cases: two marks
in a row, a mark at the end of a text, right-to-left text, the smallest width a text can take. Our
renderer no longer uses that engine, so they are read, not taken.

In the framework: one rule in "Text" of [component-style.md](../component-style.md), and no change
to what a developer writes.

- A translator puts `\u00ad` in a word that is long for its place, between the parts of a compound
  ("Wiederherstellungs\u00adpunkte"), and nowhere else.
- Written as `\u00ad` in the JSON file, it can be seen in a review; the character itself cannot.
- That our message files and their tools keep the mark as it is was not tried.

**What proves it:** the pictures of section 1 with hyphens, on both architectures; a mark whose
hyphen just fits and just does not; no system font opened for a mark; the copied text unchanged.

**What it leaves:** a long word without a mark is still cut anywhere.

## 6. What is to be decided

- **The coordinator:** whether the first step is built now.
- **The owner:** whether we take patterns, and for which languages. This follows the languages we
  ship (Q153). Recommended: not yet; when a second language ships, way C with the languages under
  permissive terms, and a question to the owner for each other one.
- **The owner:** whether a button whose label does not fit may use a second line. Today it ends in
  "…", and no hyphen changes that. Recommended: keep one line; a translation too long for its button
  is shortened.

## Not read or not tried

- The license texts of LibreOffice's Dutch, Polish, Czech and Russian files.
- Which languages macOS's function knows.
- Whether the product image carries `libhyphen` itself.
- What screen readers say of a word with a soft hyphen.
- x86_64: the pictures are from arm64.

## Sources

- License changes in the TeX project, dated: its
  [CHANGES](https://github.com/hyphenation/tex-hyphen/blob/master/hyph-utf8/doc/generic/hyph-utf8/CHANGES)
  file. Its table of languages: `https://www.hyphenation.org/`.
- `hypher`: its README (sizes), its `NOTICE` (license of each language) and the sizes in its tree.
- LibreOffice: the `README_hyph_*` files and the sizes in its tree.
- Android's copy:
  `https://android.googlesource.com/platform/external/hyphenation-patterns/`.
- macOS: `CFStringGetHyphenationLocationBeforeIndex` in Apple's documentation.
- The soft hyphen in the line-breaking rules, and the spelling changes at a cut:
  [Unicode Annex 14, section 5.4](https://www.unicode.org/reports/tr14/).
