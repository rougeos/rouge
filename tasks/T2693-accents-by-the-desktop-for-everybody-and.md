---
id: T2693
title: Accents by the desktop for everybody, and a held letter that offers its accents: the trial
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T03:24Z
parent: T332
---

## Goal

Two things are tried in real apps before they are built for everybody (the owner on T332, 2026-12-30).

First, every app that can take text from the desktop is offered it, and the desktop makes the accents there. Today only somebody with Chinese or Korean has that.

Second, a held letter opens a small menu of its accents beside the text, chosen with a number or a click, as on the Mac.

## Done when

- [ ] With text input offered to everybody, ordinary and very fast typing come out as today in GTK 3, GTK 4, Qt 6, Firefox, Chromium, Electron, LibreOffice, terminals and our own apps, or what differs is known
- [ ] It is known in which of them a held letter can be replaced by its accent, and how, without a letter lost or doubled
- [ ] Terminals, games and password fields keep a held key as it is today
- [ ] A page proposes how it is built: the rules, which letters offer what in each language, and what the settings are

## Log

- 2026-12-30T02:48Z started
- 2026-12-30T02:53Z Trial code and harness on kit/t2693-accents (test hooks only); first hosted jobs being started (GTK 3, GTK 4, Qt 6, browsers, terminals, LibreOffice, ours).
- 2026-12-30T03:20Z GTK 4 trial (run gh-52666403131) all green: accents and order right with text input offered, held e replaced by delete-and-commit 5 of 5 in every case. Jobs for the other apps started.
- 2026-12-30T03:24Z Letters and accents by language, for the menu's look (T2699): desktop/compositor/data/accent-letters.json on kit/t2693-accents, from Unicode CLDR 48 (Unicode License V3, desktop/compositor/data/NOTICE). Its "rule" field says how a menu is filled: the person's languages, then the layout's, then a common set, nine at most.
