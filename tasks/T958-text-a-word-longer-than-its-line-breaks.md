---
id: T958
title: Text: a word longer than its line breaks with a hyphen where its language says
status: in-progress
owner: t251-fonts
area: kit
created: 2026-12-23
updated: 2026-12-23T19:32Z
---

## Goal

A word that is longer than its line is cut between two letters today, wherever the line ends, with no hyphen.

In a pane 220 points wide, the German title "Keine Wiederherstellungspunkte" is drawn as "Wiederherstellungspun" and, on the next line, "kte". It should read "Wiederherstellungs-" and "punkte".

It was seen in the pictures of the empty state (T951, iteration 1). It is not that control's: any text that wraps in a narrow place does the same, and languages with long compounds meet it most.

Reading the renderer's source at our pin, no hyphenation was found, and none for a soft hyphen written in the text either.

Where a word may be cut depends on its language, so this asks for a dictionary of each. A dictionary is data with a license of its own.

The first step is a page on what exists, with no code: which dictionaries there are, for which languages, under which licenses and of what size, and whether soft hyphens placed by a translator would be enough to begin with.

## Done when

- [x] A page says which hyphenation dictionaries exist, for which languages, with their licenses and sizes, and what each way would cost.
- [ ] A decision on whether we take one, and for which languages.

## Log

- 2026-12-23T19:07Z started: The first page only, on kit/t958-hyphens, from kit/base-d3. Names, sizes and licenses from their own pages; no pattern file is downloaded.
- 2026-12-23T19:32Z The page is written: kit/docs/proposals/hyphens.md on kit/t958-hyphens, ea49536b6.
  - A correction to the goal: a soft hyphen in the text already chooses where the word breaks; only the hyphen is not drawn (pictures of hosted job gh-51416989967, arm64).
  - Found beside it: the first text with a soft hyphen makes an app open 84 of the test runner's 164 font files, against none without it.
  - Smallest first step, with no data: draw the hyphen, count its width, and search no font for the mark. It does not help buttons, which keep one line.
  - If patterns are taken later: hypher (MIT or Apache-2.0, 48 languages, 1.1 MiB in all), with a license for each language.
  - Still open: the decision on patterns and languages, which follows Q153.
- 2026-12-23T19:32Z checked: A page says which hyphenation dictionaries exist, for which languages, with their licenses and sizes, and what each way would cost.
