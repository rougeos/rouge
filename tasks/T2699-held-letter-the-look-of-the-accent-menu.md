---
id: T2699
title: Held letter: the look of the accent menu
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T03:46Z
waiting: the owner
parent: T332
preview: canvas kit/t2699-accent-menu: Accents: hold a letter; Accents: e, a, o, n, s, c and a capital; Accents: more than nine; Accents: a language's own first; Accents: the other way, numbers beside; Accents: increased contrast; Accents: what a screen reader hears; Keyboard: hold a letter
---

## Goal

Holding a letter opens a small menu of its accents beside the text, each with a number, as on the Mac (the owner on T332, 2026-12-30). This is the look of that menu and of the setting, shown to the owner in the canvas.

How it reaches other apps is tried in T2693.

## Thread

- 2026-12-30T03:36Z agent, iteration 1: A held letter opens one row of accents beside the caret, numbers under; the choice is in Settings, Keyboard.
  - Try the first tab: click the field, hold e, then press a number. Compare the tab with numbers beside.
  - your turn: is this the look (numbers under), or what should change?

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
