---
id: T1774
title: Compositor: the keyboard types with the layout that was chosen, and a change holds at once
status: in-progress
owner: t1774-keyboard-layout
area: kit
created: 2026-12-26
updated: 2026-12-26T20:43Z
---

## Goal

The desktop takes the keyboard's layout once, as it starts, from variables that nothing on the image sets. So everybody types with the American layout, whatever was chosen at installation. That holds for the password too.

The computer's own setting is kept by a service of the system (locale1), which the installer and the first-start setup write to. The compositor reads the layout there and follows a change.

In the setup it matters most: a person picks a keyboard on one page and types a name and a password on the next ones.

Several layouts for one person, with a key to switch between them, come later. Their look is a design round of its own.

Found on 2026-12-26, while the base system's draft for the setup was read (T1757).

## Done when

- [ ] The compositor types with the layout and variant that the computer is set to, at the sign-in screen, in the first-start setup and in a session, without waiting for the answer at its start
- [ ] A change holds within a moment in every open window and in the password field, and a key that is held then is let go correctly; checks seen red
- [ ] A layout that does not exist, or a service that does not answer or goes away, leaves the layout that was there, with one line in the log
- [ ] Seen on an image with a layout other than the American one

## Log

- 2026-12-26T20:12Z assigned: t1774-keyboard-layout
- 2026-12-26T20:12Z started
- 2026-12-26T20:15Z Plan sent to kit-coordinator: src/layout.rs on a thread of its own, locale1 read by GetAll, keymap applied through the library, Caps and Num Lock put back, a new headless step with a fake service.
- 2026-12-26T20:18Z Order of what holds, by D421: a person's own layout, then the computer's (locale1), then the value for tests.
  - The person's own is to come as a file of the base that the compositor watches, for the start and for a change alike. Proposed to the base today (T1776 there).
- 2026-12-26T20:19Z Built: src/layout.rs, the probe's typed command, the keyboard_layout step (with LocaleBus), README. Commit f9f16f906 pushed; hosted job gh-52003209944 running.
- 2026-12-26T20:19Z The base agreed to the file for a person's own layout: /run/rouge/keyboard/<uid>.json with layout and variant, replaced by a rename, removed when there is none. Their part is T1776 and comes later; until then the computer's layout holds.
- 2026-12-26T20:43Z First commit verified on hosted arm64 (gh-52003209944: 180 PASS, 0 FAIL, unit and clippy clean). Faults put back (gh-52004393697): 8 of 9 turned their line red; the 'start waits' fault was too blunt and is run again. Second commit (the person's own file, D421) pushed.
