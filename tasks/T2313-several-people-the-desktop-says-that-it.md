---
id: T2313
title: Several people: the desktop says that it is locked, and only once the locked screen is seen
status: in-progress
owner: t2313-locked-hint
area: kit
created: 2026-12-28
updated: 2026-12-28T09:16Z
parent: T1939
---

## Goal

Piece 1 of [several-people.md](desktop/compositor/docs/proposals/several-people.md), section 13.

The login service has a mark that says whether a session is locked (LockedHint). Our desktop sets it, by the table in section 3 of the page: after the first locked picture is on every screen, and never before.

The base's part of the change from one person to another rests on it. It needs none of the other pieces.

## Done when

- [ ] Two sessions on a virtual card: the mark comes only after a shown locked picture, a screen added while locking delays it, and a compositor that was ended leaves none; each seen red once
- [ ] On main, and the base's coordinator told of the commit

## Log

- 2026-12-28T06:59Z assigned: t2313-locked-hint
- 2026-12-28T06:59Z started
- 2026-12-28T07:04Z Built on kit/t2313-locked-hint (5d9dc2b79): the mark is told by login.rs's thread; a step test/steps/locked_hint.py; page sentences.
  - Hosted jobs started: arm64 gh-52244628041 (clean, neighbors, five faults, unit tests, clippy), x86_64 gh-52244635224 (clean and neighbors).
- 2026-12-28T07:36Z Done on kit/t2313-locked-hint (d268d7edf, main merged in), not landed.
  - Hosted arm64 gh-52246652289: step 32 lines 0 failed on both renderers; five faults each turned its line red; unit tests 504 passed; clippy clean.
  - Hosted x86_64 gh-52244635224: step 32 lines, neighbors (lock, sleep, screens steps) 269 lines, 0 failed; arm64 gh-52244628041 had the same before its faults.
  - Not tried: a real login service, two sessions on a virtual card, a real screen. Those wait for an image test; its lines are in the report to kit-coordinator.
- 2026-12-28T08:18Z Main with T2208 merged: head 0336617da. Hosted arm64 gh-52253890607: locked_hint, lock_table, lock_line, switcher on both renderers, 260 lines, 0 failed; unit tests 506 passed.
- 2026-12-28T08:28Z Accepted at 0336617da; in the 54th's joint tree.
- 2026-12-28T09:16Z On main with 934a62375. Left: the image's own test of it.
