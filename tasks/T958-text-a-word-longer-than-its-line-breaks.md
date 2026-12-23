---
id: T958
title: Text: a word longer than its line breaks with a hyphen where its language says
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T18:10Z
---

## Goal

A word that is longer than its line is cut between two letters today, wherever the line ends, with no hyphen.

In a pane 220 points wide, the German title "Keine Wiederherstellungspunkte" is drawn as "Wiederherstellungspun" and, on the next line, "kte". It should read "Wiederherstellungs-" and "punkte".

It was seen in the pictures of the empty state (T951, iteration 1). It is not that control's: any text that wraps in a narrow place does the same, and languages with long compounds meet it most.

Reading the renderer's source at our pin, no hyphenation was found, and none for a soft hyphen written in the text either.

Where a word may be cut depends on its language, so this asks for a dictionary of each. A dictionary is data with a license of its own.

The first step is a page on what exists, with no code: which dictionaries there are, for which languages, under which licenses and of what size, and whether soft hyphens placed by a translator would be enough to begin with.

## Done when

- [ ] A page says which hyphenation dictionaries exist, for which languages, with their licenses and sizes, and what each way would cost.
- [ ] A decision on whether we take one, and for which languages.
