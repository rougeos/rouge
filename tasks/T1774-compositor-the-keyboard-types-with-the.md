---
id: T1774
title: Compositor: the keyboard types with the layout that was chosen, and a change holds at once
status: in-progress
owner: t1774-keyboard-layout
area: kit
created: 2026-12-26
updated: 2026-12-28T02:39Z
blocked: Three of four are done. Left is the first item on an image: the chosen layout at the sign-in screen and in the setup.
---

## Goal

The desktop takes the keyboard's layout once, as it starts, from variables that nothing on the image sets. So everybody types with the American layout, whatever was chosen at installation. That holds for the password too.

The computer's own setting is kept by a service of the system (locale1), which the installer and the first-start setup write to. The compositor reads the layout there and follows a change.

In the setup it matters most: a person picks a keyboard on one page and types a name and a password on the next ones.

Several layouts for one person, with a key to switch between them, come later. Their look is a design round of its own.

Found on 2026-12-26, while the base system's draft for the setup was read (T1757).

## Done when

- [ ] The compositor types with the layout and variant that the computer is set to, at the sign-in screen, in the first-start setup and in a session, without waiting for the answer at its start
- [x] A change holds within a moment in every open window and in the password field, and a key that is held then is let go correctly; checks seen red
- [x] A layout that does not exist, or a service that does not answer or goes away, leaves the layout that was there, with one line in the log
- [x] Seen on an image with a layout other than the American one

## Log

- 2026-12-26T20:12Z assigned: t1774-keyboard-layout
- 2026-12-26T20:12Z started
- 2026-12-26T20:15Z Plan sent to kit-coordinator: src/layout.rs on a thread of its own, locale1 read by GetAll, keymap applied through the library, Caps and Num Lock put back, a new headless step with a fake service.
- 2026-12-26T20:18Z Order of what holds, by D421: a person's own layout, then the computer's (locale1), then the value for tests.
  - The person's own is to come as a file of the base that the compositor watches, for the start and for a change alike. Proposed to the base today (T1776 there).
- 2026-12-26T20:19Z Built: src/layout.rs, the probe's typed command, the keyboard_layout step (with LocaleBus), README. Commit f9f16f906 pushed; hosted job gh-52003209944 running.
- 2026-12-26T20:19Z The base agreed to the file for a person's own layout: /run/rouge/keyboard/<uid>.json with layout and variant, replaced by a rename, removed when there is none. Their part is T1776 and comes later; until then the computer's layout holds.
- 2026-12-26T20:43Z First commit verified on hosted arm64 (gh-52003209944: 180 PASS, 0 FAIL, unit and clippy clean). Faults put back (gh-52004393697): 8 of 9 turned their line red; the 'start waits' fault was too blunt and is run again. Second commit (the person's own file, D421) pushed.
- 2026-12-26T21:08Z Both commits verified on arm64 (gh-52006726020: 461 unit, clippy clean, 218 PASS, 0 FAIL, 0 UNJUDGED; the 5 remaining faults each turned their line red). Merged main (thirty-second build). Final jobs on arm64 and x86_64 running.
- 2026-12-26T21:17Z checked: A change holds within a moment in every open window and in the password field, and a key that is held then is let go correctly; checks seen red
- 2026-12-26T21:17Z checked: A layout that does not exist, or a service that does not answer or goes away, leaves the layout that was there, with one line in the log
- 2026-12-26T21:17Z Final jobs passed on both types at a2bebb1c1 (main of the thirty-second build merged): arm64 gh-52008861793 and x86_64 gh-52008869489, each 461 unit tests, clippy clean, 226 PASS, 0 FAIL, 0 UNJUDGED.
  - Not done: the first 'Done when' item outside the headless check (the setup's unit is not made), and a try on an image.
  - Ready for the coordinator's review.
- 2026-12-26T21:20Z Read whole by the coordinator (a2bebb1c1; gh-52008861793 and gh-52008869489, 226 lines each, none red). Accepted, with one repair: the line in the log that the service has gone.
  - The locale service ends by itself when nobody asks it for a while, so a healthy session would warn of it every time.
  - Beside it, tasks of their own: the light of Caps Lock (T1795), Command as the key for shortcuts (T1796), more than one layout and layouts without Latin letters (T1797).
- 2026-12-26T21:21Z Accepted by the coordinator for the thirty-third with one repair: a locale service that goes (it ends itself when idle) is no line, and an empty layout is information, not a warning.
- 2026-12-26T21:36Z Joined to the thirty-third build by the coordinator (da0aea083, with T1795 as c356a5520).
- 2026-12-26T22:06Z On main since 2026-12-26 with the thirty-third build (eed399c41). Left: the first and the last item, on an image with a layout other than the American one.
- 2026-12-26T23:46Z Nothing left for the agent: landed on main in the thirty-third build; waiting for the coordinator to close it.
- 2026-12-27T03:33Z Seen on the test PC, on main's image with the thirty-third build, with a German layout set while the desktop ran.
  - A text field took the change at once: y and z changed places, with Caps Lock too, and the key's light followed on both keyboards.
  - The lock screen's password field uses the layout: the hyphen of the test password was typed with the German key, and the screen opened.
  - In that build the last layout stays when the computer's layout is taken away again. The newer builds say "the computer has none" there, so nothing to repair.
  - Not seen: the sign-in screen and the first-start setup with another layout.
- 2026-12-27T03:33Z checked: Seen on an image with a layout other than the American one
- 2026-12-28T02:39Z blocked: Three of four are done. Left is the first item on an image: the chosen layout at the sign-in screen and in the setup.
