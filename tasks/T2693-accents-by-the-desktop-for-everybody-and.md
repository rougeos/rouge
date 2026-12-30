---
id: T2693
title: Accents by the desktop for everybody, and a held letter that offers its accents: the trial
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T05:25Z
parent: T332
---

## Goal

Two things are tried in real apps before they are built for everybody (the owner on T332, 2026-12-30).

First, every app that can take text from the desktop is offered it, and the desktop makes the accents there. Today only somebody with Chinese or Korean has that.

Second, a held letter opens a small menu of its accents beside the text, chosen with a number or a click, as on the Mac.

## Done when

- [ ] With text input offered to everybody, ordinary and very fast typing come out as today in GTK 3, GTK 4, Qt 6, Firefox, Chromium, Electron, LibreOffice, terminals and our own apps, or what differs is known
- [ ] It is known in which of them a held letter can be replaced by its accent, and how, without a letter lost or doubled
- [x] Terminals, games and password fields keep a held key as it is today
- [x] A page proposes how it is built: the rules, which letters offer what in each language, and what the settings are

## Log

- 2026-12-30T02:48Z started
- 2026-12-30T02:53Z Trial code and harness on kit/t2693-accents (test hooks only); first hosted jobs being started (GTK 3, GTK 4, Qt 6, browsers, terminals, LibreOffice, ours).
- 2026-12-30T03:20Z GTK 4 trial (run gh-52666403131) all green: accents and order right with text input offered, held e replaced by delete-and-commit 5 of 5 in every case. Jobs for the other apps started.
- 2026-12-30T03:24Z Letters and accents by language, for the menu's look (T2699): desktop/compositor/data/accent-letters.json on kit/t2693-accents, from Unicode CLDR 48 (Unicode License V3, desktop/compositor/data/NOTICE). Its "rule" field says how a menu is filled: the person's languages, then the layout's, then a common set, nine at most.
- 2026-12-30T03:40Z First results (GTK 4, foot, alacritty, kitty, xfce4-terminal, konsole): text input offered keeps order and accents right; terminals that are offered it say purpose terminal or send no surrounding text, and ignore (or die on) a deletion, so the menu is for fields that send surrounding text only. Editor and completion trials running.
- 2026-12-30T03:48Z Matrix of GTK 3, GTK 4, Qt 6, Firefox, Chromium, Electron, ours, terminals read. Offered to everybody, typing and order stay right. Making the desktop type the letters in every app fixes Qt 6's out-of-order accents but takes keydown from web pages ("Process" or none), so an editor that reads keys writes nothing: the proposal is to make accents only where the app leaves them (GTK 4). Reruns of the replacement with the field asked at the menu, and LibreOffice, running.
- 2026-12-30T04:08Z Found: in GTK 4 the desktop sends every letter as text once text input is offered (today too, for a person with a typing method), and GtkSourceView's vim mode in Text Editor then does nothing. Trying letters as keys and only accents as text in GTK 4. Also: with the field asked as the menu opens, delete and commit replaces the letter in GTK 3, Qt 6, Firefox, Chromium and Electron, also with the app stopped; VTE terminals stop taking input on delete_surrounding_text (they send no surrounding text, so the proposed rule never sends it).
- 2026-12-30T04:17Z Page as far as it has got and the letters data are pushed on kit/t2693-accents. GTK 4 with letters as keys and only accents as text: order right except with the app stopped 1.5 s. Two hosted runs still going (Text Editor's vim mode, LibreOffice). Agent rotated; a fresh one goes on.
- 2026-12-30T05:22Z Trial finished; page, table and letters data on kit/t2693-accents at 502447ff6d, trial code taken out.
  - A held letter can offer its accents in GTK 3, GTK 4, Qt 6, Firefox, Chromium and Electron; our apps and terminals get typed text only.
  - Text Editor's vim mode works when GTK 4 keeps keys as keys (run 52676458548).
  - LibreOffice stays not measured: the test could not read its document back (run 52682555086).
  - Items 1 and 2 stay open for LibreOffice; item 1 also lacks GNOME Console's order.
- 2026-12-30T05:22Z checked: Terminals, games and password fields keep a held key as it is today
- 2026-12-30T05:22Z checked: A page proposes how it is built: the rules, which letters offer what in each language, and what the settings are
- 2026-12-30T05:25Z Accepted by the coordinator. The rules for the menu are settled, and the page and its data land with the real build, after the owner's answer to T2699. Our own text fields need T2727 first.
