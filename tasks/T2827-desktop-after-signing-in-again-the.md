---
id: T2827
title: Desktop: after signing in again, the window you were typing in has the keyboard
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:15Z
---

## Goal

When the desktop's session is stopped and started again, a window that had the keyboard comes back without it. The person would have to click before they can type.

Seen so far only with the session stopped and started directly by rouge-session. A sign-out and sign-in of the account has not been tried: that comes first.

Found by Apps on 2026-12-30 with Files on image 33 (T1678). One window, Reports, had the keyboard for five seconds before the session was ended. In the new session it came back in its place, and three seconds later still nothing had the keyboard. The launcher's press gave it back.

The compositor means to do this already: the window that had the keyboard gets it when nothing else has it, no command was used and no key is held (restore.rs, restore_takes_keyboard).

## Done when

- [ ] The cause is known from a real sign-out and sign-in with one app: whether it was not kept that the window had the keyboard, or something else held it on the way back
- [ ] After signing out and in again, the window that had the keyboard has it, with no press, and typing goes there
- [ ] A window that did not have it still comes back without it, and nothing takes the keyboard from a person who has already begun something
- [ ] A check of the whole way, ending and starting the session, that is red without the repair

## Log

- 2026-12-31T00:13Z To begin with: the trial's steps and samples are in the hosted job gh-52866663896 of Apps. It looked at Files only, so another surface of the desktop may have held the keyboard.
- 2026-12-31T00:14Z Made exact, after a word from Apps: the trial stopped and started the session directly with rouge-session, with no sign-out of the account. Which surface held the keyboard meanwhile was not looked at.
- 2026-12-31T00:16Z started
- 2026-12-31T00:18Z Reproducing on image 33 in a hosted VM, reading the record after the stop and after a sign-out, with kit/t2827-keyboard-back
- 2026-12-31T00:46Z Reproduced on image 33 (run gh-52870999233): the record after the stop AND after an account sign-out says the window had the keyboard. After the start another app's window, opened by itself at the session's start (TEST image: Tasks, demo), holds it, so the restored one is refused
  - second cause found by reading: at an end nobody told, the keyboard moves on as apps end, and a later window could be written as having it
  - repair and check on kit/t2827-keyboard-back (81468113), running hosted with and without
- 2026-12-31T01:19Z keyboard_back check: green with the repair, 5 FAIL lines without it (run gh-52875730599); final runs on both processors, with busy repeats: gh-52877641730, gh-52877664545
- 2026-12-31T01:43Z Ready to review, kit/t2827-keyboard-back at 4e1521f751, not landed
  - arm64 and x86_64: clippy clean, 811 unit tests, 9 restore and window steps green, 15 busy repeats of keyboard_back with no failure (gh-52877641730, gh-52877664545)
  - not tried: an image with the repair, a sign-in typed at the sign-in screen, the menu's Sign Out
- 2026-12-31T01:44Z Read by the coordinator and joined into the 83rd build (kit/t2827-keyboard-back, 4e1521f751).
  - Cause: a window that opened by itself at the session's start took the keyboard before the restored one was there. It counts as nobody now, until the person's first press.
  - Left: the same trial on an image that has it.
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686). Left: signing out and in again on an image that has it (35)
- 2026-12-31T10:15Z OS coordinator, a real sign-out and sign-in on the test PC with image 35, with Files in front: three seconds after the password Files had the keyboard again, with no press, and typing went to it (it chose the file by its name).
  - The other six windows came back without the keyboard, as they should.
  - One round. With a sign-out and in by a person the fault does not show; what is left is the session stopped and started directly.
