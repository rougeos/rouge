---
id: T2602
title: Screen reader: go through the whole desktop with it and list what is read wrongly
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:23Z
parent: T2423
---

## Goal

The owner decided on 2026-12-29 that a built-in screen reader is part of the first release (T2423).

Go through the menu bar, the dock, the launcher, the window switcher, the notifications, the control center, the questions, sign-in, the locked screen and setup, by the keyboard alone, and note what the reader says and what it leaves out.

It is a list, not a repair. The owner was promised a number for the work after the first audit, and can still move the reader to a later release then. Files is gone through by the apps' team.

## Done when

- [ ] Each part of the desktop was gone through by the keyboard alone with Orca on a hosted machine, and what it said is kept beside what a person needed to hear
- [ ] Each fault is on a list with its place, its effect on the person and its size (small, medium, large), the worst first
- [ ] A number for the repair of the desktop, and what it rests on, is ready for the owner

## Log

- 2026-12-29T11:40Z started
- 2026-12-29T11:40Z Harness on kit/reader-audit (kit/tests/tools/orca-walk.sh): 13 places of the desktop walked with Orca on a hosted runner. First job started.
- 2026-12-29T11:57Z First walk (gh-52512833592): 10 of 13 places heard. Lock, sign-in and the administrator question did not start (harness). Second job runs those and six places that need a second look.
- 2026-12-29T12:09Z Audit written on kit/reader-audit (kit/docs/proposals/screen-reader-audit.md), second job gh-52515489942. Desktop: 2 large, 1 medium, 12 small; the stale table count is Orca's (one kit cause, medium if wanted). Sign-in screen, setup, file portal dialog not heard.
- 2026-12-29T12:10Z assigned: kit-coordinator
- 2026-12-29T12:10Z The list was read by the coordinator (kit/docs/proposals/screen-reader-audit.md on kit/reader-audit, 6b5e817fb6): 2 large faults, 1 medium, 12 small, and one of the reader itself.
  - The repairs are handed out: T2610 the screens that ask for a password, T2611 notifications, Command-Tab, the installer and smaller places, T2612 sliders and boxes, T2613 the dock by keyboard, T2603 the reader's own keys.
  - Not heard yet: sign-in, the installer's last pages, real apps' menus.
- 2026-12-29T15:23Z The first audit is on main (038043d043), with the repairs of ten of its rows.
