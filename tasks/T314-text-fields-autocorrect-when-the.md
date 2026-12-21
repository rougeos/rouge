---
id: T314
title: Text fields: autocorrect when the correction is near certain
status: in-progress
owner: autocorrect research agent
area: kit
created: 2026-12-21
updated: 2026-12-21T09:39Z
---

## Goal

The owner, 2026-12-21:

"New task, since we're going to use the spellcheck package:
1. Can we have autocorrect support when we have high confidence?
2. On macOS, will it use our system or Apple's?"

Text fields correct a misspelled word by themselves when the correction is near certain, and never otherwise.

First a proposal, with the choices that are the owner's: what counts as high confidence (measured on real typos, with the rate of wrong corrections), how a correction is shown and undone, where it is off (passwords, code, names), the setting, and which engine does it on macOS (Apple's, which the framework already uses there for spelling, or ours).

Then the build, in the order the plan gives it.

## Done when

- [ ] What exists today: what the spell checker gives on Linux (suggestions, their order, no score) and what the framework uses on macOS, read from the code at our pin
- [ ] A confidence rule proposed and measured on a public list of real typos: corrections made, wrong corrections made, words left alone
- [ ] A proposal (kit/docs/proposals/autocorrect.md): the rule, the interaction (how a correction shows, how it is undone), the prop and the setting, macOS, the data it needs and its licenses, the effort
- [ ] The choices put to the owner
- [ ] Built and checked, after the owner's answer

## Log

- 2026-12-21T09:34Z started
- 2026-12-21T09:38Z Point 1, what exists today, read from the renderer's sources at the pin (3c837460) and from kit/crates:
  - Our text fields check no spelling today, on Linux or macOS: the renderer's field checks only when the element is built with spellcheck(true) (off by default), and kit/crates/backend-rune never sets it. The hunspell feature is compiled in but unused. No prop for it exists on our side.
  - Linux (rune-spell over spellbook 0.4.2): is-a-word-wrong ranges, suggest(word) capped at 5, in spellbook's fixed order (REP table, swaps, keyboard KEY row, extra, missing, moved, wrong letter, two words; n-gram only when nothing better), with no score or distance. learn(word) is in memory, per app, lost at quit (at most 4,096 words). Languages: LANGUAGE/LC_ALL/LC_MESSAGES/LANG, plus en-US when none is English; a word is wrong only if every active dictionary rejects it. Tokens with / @ _ backtick = < > { } :: digits or inner capitals are never marked.
  - No autocorrect anywhere in the renderer. Its edit model has the hook it needs: a substitution step (smart quotes, dashes, a text-replacement table) that fires when a word ends (space, punctuation, Return), as its own undo step, never in secure fields, code blocks or code marks, with several carets, or on a multi-character input-method commit. Off by default; our backend does not turn it on.
  - macOS: AppKit's NSSpellChecker, asked for spelling only (requestCheckingOfString with NSTextCheckingTypeSpelling), guesses for suggestions, learnWord into the system's learned words. Never asks for corrections (no NSTextCheckingTypeCorrection, no correctionForWordRange) and never reads the system's Correct spelling automatically switch. The field is the renderer's own drawn field (text input through winit), not an NSTextView, so AppKit's own autocorrect does not run in it.
  - So the answer to the owner's second question, today: neither. Nothing corrects on macOS now. Spelling marks, once turned on, would come from Apple's checker.
- 2026-12-21T09:39Z The coordinator verified the first finding (nothing under kit/crates asks the renderer for spell checking) and corrected what the owner had been told. Turning checking on is its own task, T317, started now; the proposal here goes on.
