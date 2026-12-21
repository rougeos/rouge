---
id: T314
title: Text fields: autocorrect when the correction is near certain
status: done
owner: autocorrect research agent
area: kit
created: 2026-12-21
updated: 2026-12-21T11:51Z
---

## Goal

The owner, 2026-12-21:

"New task, since we're going to use the spellcheck package:
1. Can we have autocorrect support when we have high confidence?
2. On macOS, will it use our system or Apple's?"

Text fields correct a misspelled word by themselves when the correction is near certain, and never otherwise.

First a proposal, with the choices that are the owner's: what counts as high confidence (measured on real typos, with the rate of wrong corrections), how a correction is shown and undone, where it is off (passwords, code, names), the setting, and which engine does it on macOS (Apple's, which the framework already uses there for spelling, or ours).

Then the build, in the order the plan gives it.

## Choice

Autocorrect is possible, for typing slips only. The proposal is in kit/docs/proposals/autocorrect.md on the branch kit/t314-autocorrect.

Measured: the recommended rule fixes about half of typing slips, 97% of its corrections right. It wrongly changes about 0.2 to 0.5 correct words per 10,000 words of everyday English, and 1.3 in encyclopedic text. In German it is about 0.4.

Five choices, my recommendation first in each:

(a) The rule on our OS: careful (above); or bolder (56% of slips fixed, two to three times the wrong changes); or no autocorrect for now, red marks only.

(b) macOS: Apple's correction, its bubble and the user's system switch, as for cursors; or ours everywhere.

(c) Taking a correction back: Backspace right after restores what was typed, plus Undo, a small bubble under the word and Change Back in the menu; or the Mac's own Backspace (it deletes the space, then shows the bubble); or no bubble.

(d) The word-frequency data: a permissive source, measured again before shipping; or accept a CC BY-SA (copyleft) list, the one measured here.

(e) The prop: one prop, spelling, with off, check or correct (on by default for TextArea, check for TextInput, off for search and passwords); or two booleans.

1. All five as recommended
2. As recommended, with changes I'll write
3. No autocorrect for now

Lean: 1

## Answer

- 2026-12-21T11:40Z option 1: All five as recommended; CC BY-SA might be acceptable, but let's try permissive first.

## Done when

- [x] What exists today: what the spell checker gives on Linux (suggestions, their order, no score) and what the framework uses on macOS, read from the code at our pin
- [x] A confidence rule proposed and measured on a public list of real typos: corrections made, wrong corrections made, words left alone
- [x] A proposal (kit/docs/proposals/autocorrect.md): the rule, the interaction (how a correction shows, how it is undone), the prop and the setting, macOS, the data it needs and its licenses, the effort
- [x] The choices put to the owner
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
- 2026-12-21T09:47Z Measurement set up (throwaway program under build/t314, spellbook 0.4.2, LibreOffice en_US and de_DE_frami, run in an OrbStack machine through the shared lock).
  - Typo lists (used locally, not shipped): Mitton's Birkbeck, Holbrook, Aspell and Wikipedia files (no license stated); German Wikipedia's Liste von Tippfehlern, 1,200 pairs (CC BY-SA).
  - Correct text: Leipzig Corpora Collection sentence samples, about 600,000 words each of English news 2023, web 2018 and Wikipedia 2016, and German news 2023 and Wikipedia 2021.
  - Frequency lists for the rule: FrequencyWords from OpenSubtitles 2018, top 50,000 (content CC BY-SA: fine to measure with, copyleft to ship).
  - Ten rule variants, from the first suggestion always to the most frequent one-edit word ten times ahead of the next, with guards and a keyboard filter.
- 2026-12-21T10:10Z First round of measurement (English), what it showed:
  - The checker's first suggestion, taken always, is wrong for 15% (Wikipedia's list) to 71% (children's misspellings) of rejected typos, and changes 75 to 130 words per 10,000 of ordinary text: unusable as is.
  - Taking only a word one edit away, the most frequent by far, keeping the first letter, cuts the changes on text to 5 to 8 per 10,000 words, with 96 to 98% of corrections right on Wikipedia's list and on synthetic typing slips.
  - What is left on text: names at the start of a sentence, newer words the 2020 dictionary lacks (crypto, influencers, esports), British spellings under an American dictionary, and one correction into a slur: a never-into list is needed.
  - Round two adds: never a word with a capital, a larger list of known words to protect, British spellings counted apart; German with it.
- 2026-12-21T10:27Z Round two of the measurement finished (English and German), and every change of the recommended rule on correct text was read by hand.
  - Recommended rule P: the most frequent dictionary word one edit away, at least 30 times the next and in the top 20,000; first letter kept; the typed word not among the 300,000 most common; never a word with a capital; a never-into list.
  - English slips: 51% fixed, 97.3% of corrections right. Wikipedia's list: 98.2% right. Large Birkbeck file (30,497 typos): 15% corrected, 75% right (people who do not know the word: left to the red mark on purpose).
  - Correct words wrongly changed, read by hand: about 0.2 per 10,000 words of English news, 0.5 of web text, 1.3 of Wikipedia (specialist and foreign words).
  - German: 97% right on slips, about 0.4 per 10,000 words of German news. Never touching capitals costs German most of its nouns; a German rule needs a way to tell names from nouns.
  - Bolder rule M: 56% of English slips fixed, two to three times the wrong changes.
- 2026-12-21T10:27Z Proposal pushed: kit/docs/proposals/autocorrect.md on branch kit/t314-autocorrect (one signed commit, docs only).
  - It covers what exists, the rule and its measurement, the interaction (three options, the Mac's way plus Backspace recommended), the prop (spelling: off, check, correct), the setting, macOS (Apple's there, as for cursors), data and licenses, and six stages of about 18 to 27 days.
- 2026-12-21T10:27Z checked: What exists today: what the spell checker gives on Linux (suggestions, their order, no score) and what the framework uses on macOS, read from the code at our pin
- 2026-12-21T10:27Z checked: A confidence rule proposed and measured on a public list of real typos: corrections made, wrong corrections made, words left alone
- 2026-12-21T10:27Z checked: A proposal (kit/docs/proposals/autocorrect.md): the rule, the interaction (how a correction shows, how it is undone), the prop and the setting, macOS, the data it needs and its licenses, the effort
- 2026-12-21T10:27Z asked: Autocorrect is possible, for typing slips only. The proposal is in kit/docs/proposals/autocorrect.md on the branch kit/t314-autocorrect. Measured: the recommended rule fixes about half of typing slips, 97% of its corrections right. It wrongly changes about 0.2 to 0.5 correct words per 10,000 words of everyday English, and 1.3 in encyclopedic text. In German it is about 0.4. Five choices, my recommendation first in each: (a) The rule on our OS: careful (above); or bolder (56% of slips fixed, two to three times the wrong changes); or no autocorrect for now, red marks only. (b) macOS: Apple's correction, its bubble and the user's system switch, as for cursors; or ours everywhere. (c) Taking a correction back: Backspace right after restores what was typed, plus Undo, a small bubble under the word and Change Back in the menu; or the Mac's own Backspace (it deletes the space, then shows the bubble); or no bubble. (d) The word-frequency data: a permissive source, measured again before shipping; or accept a CC BY-SA (copyleft) list, the one measured here. (e) The prop: one prop, spelling, with off, check or correct (on by default for TextArea, check for TextInput, off for search and passwords); or two booleans. (1: All five as recommended; 2: As recommended, with changes I'll write; 3: No autocorrect for now)
- 2026-12-21T10:27Z checked: The choices put to the owner
- 2026-12-21T11:40Z answered: option 1 (All five as recommended); CC BY-SA might be acceptable, but let's try permissive first.
- 2026-12-21T11:51Z Answered by the owner: 'All five as recommended; CC BY-SA might be acceptable, but let's try permissive first.' Recorded as D216 on main (f23d552f), with the study (kit/docs/proposals/autocorrect.md). The build is T343; spell checking with the spelling prop lands first (T317).
- 2026-12-21T11:51Z done

## Result

Autocorrect decided (D216): the careful rule, Apple's on macOS, Backspace restores, a permissive data source first, one spelling prop. The study is on main; the build is T343.
