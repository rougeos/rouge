---
id: T2699
title: Held letter: the look of the accent menu
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T12:02Z
waiting: the owner
parent: T332
preview: canvas kit/t2699-accent-menu: Accents: try both ways; Accents: e, a, o, n, s, c and a capital; Accents: more than nine; Accents: a language's own first; Accents: increased contrast; Accents: what a screen reader hears; Keyboard: hold a letter
---

## Goal

Holding a letter opens a small menu of its accents beside the text, each with a number, as on the Mac (the owner on T332, 2026-12-30). This is the look of that menu and of the setting, shown to the owner in the canvas.

How it reaches other apps is tried in T2693.

## Thread

- 2026-12-30T03:36Z agent, iteration 1: A held letter opens one row of accents beside the caret, numbers under; the choice is in Settings, Keyboard.
  - Try the first tab: click the field, hold e, then press a number. Compare the tab with numbers beside.
  - your turn: is this the look (numbers under), or what should change?
- 2026-12-31T11:54Z owner: Way too big.
  - And also show me example of the other mode so that I can test both.
- 2026-12-31T11:55Z agent, state: seen, reading what is there
- 2026-12-31T11:55Z agent: Much smaller it gets: the menu goes down to about the height of a line and a half of text, with its letters at the size of the text beside it.
  - You will be able to try everything in one field, with switches over it:
  - Numbers under the letters, or beside them.
  - What a held letter does: it opens the menu, or it repeats (eeeee).
  - The accent key and then the letter (´ then e) works in both, as it will on a layout that has that key.
  - If you meant only one of these with "the other mode", it is there too.
- 2026-12-31T11:55Z agent, state: Making it much smaller, and one field where both modes can be tried
- 2026-12-31T12:02Z agent, iteration 2: Much smaller, and both modes to try. Open "Accents: try both ways".
  - The menu is 35 points high, it was 58. Its letters are the size of the text you type.
  - "A held letter" switches between opening the menu and repeating (eeeee).
  - "Numbers" switches between under the letters and beside them.
  - The accent key works in both: type ' or ` or ^ or " or ~, and then a letter. Those stand in for the accent keys that a US keyboard does not have.
  - After a switch you may have to click the field again. This round was tested without a real keyboard, so tell me if a key does nothing.
  - Your turn: is the size right, and do you want the numbers under or beside?

## Done when

- [ ] The canvas shows the menu for a few letters, beside a caret, in light and dark, with the pointer and the keys working over a pretend text
- [ ] The setting is shown where it stands in Settings
- [ ] The owner has said that it is right

## Log

- 2026-12-30T03:23Z started
- 2026-12-30T03:27Z The accent bar, its canvas entries (with a field to hold a letter in) and the Settings row are written and committed on kit/t2699-accent-menu. Types pass. The worktree has no matching macOS module: asking the branch run for one.
- 2026-12-30T03:36Z preview: canvas kit/t2699-accent-menu: Accents: hold a letter; Accents: e, a, o, n, s, c and a capital; Accents: more than nine; Accents: a language's own first; Accents: the other way, numbers beside; Accents: increased contrast; Accents: what a screen reader hears; Keyboard: hold a letter
- 2026-12-30T03:36Z Iteration 1 posted. Looked at off screen in light and dark, at 1, 1.5 and 2. The key handling of the pretend field was run on its own (8 of 8 cases); a real held key in the preview window was not tried. Increased contrast is a proposed look: the framework draws nothing differently for it today.
- 2026-12-30T03:46Z Tried on the macOS test machine, opened by preview-mac, with posted key events (default press-and-hold setting): repeats arrive, no system popup, one plain letter before the bar.
  - Passed: number, click, arrows and Return, Escape, typing on, a second letter held, e typed twice quickly, Shift-E, the Settings drop-down.
  - Fixed: a letter still down after a number or Escape opened the bar again (75b4078d57 had it).
- 2026-12-31T11:55Z The owner, 2026-12-31 11:54Z, on iteration 1, word for word:
  - "Way too big."
  - "And also show me example of the other mode so that I can test both."
- 2026-12-31T11:55Z assigned: t2699-accent-menu
- 2026-12-31T11:56Z Round 2 started: the menu much smaller, and one entry with switches to try both ways (numbers under or beside; a held letter opens the menu or repeats; accent key then letter).
- 2026-12-31T12:00Z preview: canvas kit/t2699-accent-menu: Accents: try both ways; Accents: e, a, o, n, s, c and a capital; Accents: more than nine; Accents: a language's own first; Accents: increased contrast; Accents: what a screen reader hears; Keyboard: hold a letter
- 2026-12-31T12:00Z Round 2 is on kit/t2699-accent-menu and in the preview: the menu is about 35 points high (was 58), a cell 20 wide (was 32), letters 13 (were 22), numbers 11.
  - The first entry, "Accents: try both ways", has switches for numbers under or beside and for a held letter (menu or repeats); ' ` ^ " ~ stand for the accent keys.
  - Checked: types, 10 unit tests of the keys, off-screen pictures in light and dark at 1x and 2x. Not tried with real keys in a window.
- 2026-12-31T12:02Z assigned: kit-coordinator
