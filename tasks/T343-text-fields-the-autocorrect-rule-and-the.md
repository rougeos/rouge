---
id: T343
title: Text fields: the autocorrect rule and the field's correction (stages 2 and 3)
status: in-progress
owner: spell-check agent
area: kit
created: 2026-12-21
updated: 2026-12-21T12:35Z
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
