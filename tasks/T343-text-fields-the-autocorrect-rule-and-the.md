---
id: T343
title: Text fields: the autocorrect rule and the field's correction (stages 2 and 3)
status: in-progress
owner: spell-check agent
area: kit
created: 2026-12-21
updated: 2026-12-21T12:44Z
---

## Goal

Decided by the owner on 2026-12-21 (D216, answering T314: 'All five as recommended'; on the data: 'CC BY-SA might be acceptable, but let's try permissive first.'): our text fields correct a typing slip by themselves when the correction is near certain.

The study, with the rule, its measurements and the stages, is kit/docs/proposals/autocorrect.md. Spell checking with the one spelling prop lands first (T317).

This task builds stages 2 and 3: the rule beside the checker's suggestions, and the field's correction with its own undo step, Backspace right after restoring what was typed, never in a composition, a secure field or with several carets. Both are commits on our fork of the renderer, on today's base, handed to the coordinator as patch files.

Before anything ships: a permissive source for the frequency list and the list of known words, its license read directly, and the measurement repeated on it against the study's figures.

Later, each its own task: the mark and the bubble (a design round with the owner first), learned words and the switches (with the Settings app), macOS (Apple's correction).

## Done when

- [ ] A permissive frequency source is found, its terms read directly and quoted, and the rule measured again on it: slips fixed, corrections right, wrong changes per 10,000 words, in English and German, beside the study's figures; if it is clearly worse, the figures go to the owner with the CC BY-SA list's
- [ ] The rule as the study's careful variant, with its guards and the never-into list, and the measurement kept as its test with the study's numbers as floors
- [ ] Typing 'teh ' in a text area gives 'the '; Undo and Backspace right after give 'teh ' back; nothing is corrected in a composition, a secure field, a search field or a field set to check or off: behaviour checks through the real input path, written first and seen to fail
- [ ] The patches are on the fork with their notes and proving checks, and in the port's table

## Log

- 2026-12-21T12:35Z started
- 2026-12-21T12:40Z Started on item 1 only (the permissive frequency source), as the coordinator asked; no rule code, no fork commit.
  - The study's measurement program is not on disk: build/t314 holds its data (typo lists, FrequencyWords, Leipzig samples, dictionaries) and two fetch scripts, but not the program, and no OrbStack machine holds it either. So the measurement is written again from the study's description (section 2.3), and run first on the study's own CC BY-SA list to show it gives the study's figures before any candidate is measured with it.
- 2026-12-21T12:44Z Sources and their terms, read so far (2026-12-21):
  - Leipzig Corpora Collection: its terms page (wortschatz.uni-leipzig.de/en/usage) and download page sit behind a bot check that answers no automated reader, and the Wayback Machine refused this client too. Search snippets of that page mention both CC BY (for downloaded corpora) and CC BY-NC (for the data in general). Not read directly, so not confirmed, and not used.
  - Google Books Ngram, version 20200217: read directly at storage.googleapis.com/books/ngrams/books/datasetsv3.html: 'Usage: This compilation is licensed under a Creative Commons Attribution 3.0 Unported License.' Its 1-grams are 12.8 GB (English, 24 files) and 7.5 GB (German, 8 files); they are being streamed and reduced to word counts (1990 to 2019, and all years) under build/, four streams at low priority, nothing kept but the counts.
  - The measurement's dictionary check is spellbook 0.4.2 itself, as in the study, in a small program built in an OrbStack machine through the shared lock; the rest is Python on the Mac under nice.
- 2026-12-21T12:44Z Started with its first item only (the permissive frequency source), by the spell-check agent. One candidate's terms cannot be read (a bot check): not used. The other's license (CC BY 3.0) is read directly; its word counts are being reduced from a streamed 20 GB (English and German), nothing stored but counts. The study's measurement program was not kept: it is rewritten from the study's method, shown first to reproduce the study's figures, and committed this time.
