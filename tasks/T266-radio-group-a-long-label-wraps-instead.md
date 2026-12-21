---
id: T266
title: Radio group: a long label wraps instead of being cut
status: done
owner: kit coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T01:41Z
---

## Goal

Owner, 2026-12-21: 'The tasks app is truncating the options radio buttons. When they're [long], I can't actually read them.'

A radio's label that does not fit was cut with an ellipsis; an option has to be read to be chosen.

## Done when

- [x] A radio label that does not fit wraps and its row grows, the circle on the first line; one-line radios unchanged
- [x] The Tasks app the owner has open shows long options in full
- [x] On main with a green run

## Log

- 2026-12-21T01:15Z started
- 2026-12-21T01:15Z Fixed in the library's RadioGroup: the label wraps and the row grows (a minimum height instead of a fixed one), the circle kept on the first line by a box as tall as a one-line row.
  - Off-screen pictures on the Mac, before and after: the existing 'Radio group' entry is byte-identical in light and dark;
  - a new entry 'Radio group: long labels' shows three lines where two options were cut.
  - The Tasks app was rebuilt and reopened for the owner (no unsent text in it, read from its tree first): its two longest options on screen, 377 and 294 characters, now take 88 and 72 points instead of 24.
- 2026-12-21T01:15Z checked: A radio label that does not fit wraps and its row grows, the circle on the first line; one-line radios unchanged
- 2026-12-21T01:15Z checked: The Tasks app the owner has open shows long options in full
- 2026-12-21T01:41Z checked: On main with a green run
- 2026-12-21T01:41Z done

## Result

On main as c981ea5b (run 50706418023 green): a radio's label that does not fit wraps and its row grows; one-line radios byte-identical before and after; the owner's Tasks app shows long options in full.
