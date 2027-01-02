---
id: T3191
title: System menu: Control-Escape twice opened nothing a screen reader could find, right after an app opened
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:13Z
---

## Goal

The system menu opens each time its key is pressed, also in the first seconds after an app has opened.

Seen once by the base system's test of the menu (G43, x86_64, image 45 with desktop 95, on a runner 1.6 times slower than usual):

- By the keys, Settings was opened from the menu and had the keyboard after 0.9 seconds
- Control-Escape then gave no menu that a screen reader could find, twice, with 8 seconds of waiting each
- Settings had the keyboard the whole time
- A few seconds later in the same session the same key opened it each time
- With the pointer everything passed, and the same test had passed before with the same desktop

Not known: whether the press was lost, or the menu was drawn and not told to the screen reader, or the first press opened it unseen and the second closed it.

## Done when

- [x] The cause is known and shown by a check that fails without the repair
- [x] Repaired, with the check green on both processors and repeated under load

## Log

- 2027-01-02T05:20Z Reproduced on hosted runners under load, unrepaired. Cause seen in the logs: each opening starts the session helper anew to read the unfinished work (70 to 220 ms under load, up to 440); the menu is asked for past the compositor's 250 ms, the bar has lost the keyboard and the popup grab is refused. At load 32 on x86_64: 10 of 131 presses missed. Trying two repairs.
- 2027-01-02T05:39Z Repaired on kit/t3191-menu-key: the session helper stays while the menu is closed, and the menu waits 100 ms for the work, not 300. Checks red without each change, green with both 6 times on each processor. Rounds of 60 under load: one miss a run with the repair, always the first press after the program started (a cold start, not repaired). Now running the bar's other parts.
- 2027-01-02T05:58Z Menu bar's parts green on arm64 and x86_64 (runs 53255600488, 53255608063). Head a3be0e42be is ready for review; no whole kit run.
- 2027-01-02T05:59Z Coordinator: the repair is read and accepted (a3be0e42be) and joined into kit/joint-98 as one commit, for Desktop 98. The first press after the desktop starts is a task of its own, T3192. Left: 98's whole run, and the base system's own test of the menu on an image with 98.
- 2027-01-02T07:13Z checked: The cause is known and shown by a check that fails without the repair
- 2027-01-02T07:13Z checked: Repaired, with the check green on both processors and repeated under load
- 2027-01-02T07:13Z On main with Desktop 98 (3674a48aae), its checks green on both processors. Left: the base system's own test of the menu on image 48, where it was first seen.
