---
id: T2313
title: Several people: the desktop says that it is locked, and only once the locked screen is seen
status: in-progress
owner: t2313-locked-hint
area: kit
created: 2026-12-28
updated: 2026-12-28T07:04Z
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
