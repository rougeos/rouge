---
id: T2293
title: Copy and paste: a paste in an app's second window once put nothing in
status: done
owner: t2293-lost-copy
area: kit
created: 2026-12-28
updated: 2026-12-28T06:25Z
---

## Goal

In one run of the framework's checks (2026-12-28, arm64), a text copied in one window of an app was not there when it was pasted from the menu in the app's other window. It has been seen once.

The check copies and clicks the other window at once, with no pause between. Twenty-four further rounds on the same tree and twenty-four on `main` were green, so nothing says that a change of that day caused it.

One place to look first: the compositor takes a copy only from the app that has the keyboard. If nobody has it for a moment while it goes from one window to the other, a copy that arrives then may be passed over without a word. That is a guess.

## Done when

- [x] The cause is known, or the check says enough at its next failure to find it: what the copy was at the moment of the paste, and whether the paste was asked for
- [x] A person's copy in one window of an app is never lost when they click the app's other window right after it, shown by a check that copies and clicks without a pause

## Log

- 2026-12-28T04:45Z assigned: t2293-lost-copy
- 2026-12-28T04:45Z started
- 2026-12-28T04:50Z Read the hand-overs. Main suspect: the renderer forgets its input serial when the menu's surface goes, and a copy written after that is dropped with no word. Found the run it was seen in (52216042272, arm64, edit-menu.surface.windows). No trial yet; plan sent to kit-coordinator.
- 2026-12-28T04:57Z kit-coordinator accepted the plan (#14870): the trace without a wait decides; also try the pointer moving off the menu and Copy by keyboard. Started hosted job gh-52227913831 (arm64): control, plain / pointer-off / keys, a late copy and a dropped copy put in.
- 2026-12-28T05:17Z Cause shown with nothing slowed (gh-52229208474, arm64): Copy chosen with the pointer and the pointer moved off the menu at once loses the copy 24 of 24; left where it was, 0 of 24. The renderer forgets its input serial at the pointer's leave and drops the write with no word. The repair goes in the renderer.
- 2026-12-28T05:21Z An app has no clipboard write of its own yet. When the framework's clipboard call comes, it gets a check of its own for a write that comes late.
- 2026-12-28T05:21Z Renderer d4f2f2dd6 (pushed by kit-coordinator) and check edit-menu.surface.pointer-leaves on kit/t2293-lost-copy at e53fface4. Running: gh-52230861939 (arm64) and gh-52230874714 (x86_64), new pin green and old pin red, ten rounds each.
- 2026-12-28T05:26Z By the keyboard alone, nothing slowed, on the old renderer: the copy was lost 1 of 20 (gh-52230430993; the other window got the text cut just before). A compositor that drops every copy (put in) breaks pasting in another app and not between one app's windows.
- 2026-12-28T05:33Z The keyboard alone loses the copy too: once in 20 rounds with nothing slowed, on the pin that main has (gh-52230430993). Asked for: the late copy with keys only, red each time on the old pin and green on the new one, and 100 rounds with nothing slowed on the new one (gh-52231560420).
- 2026-12-28T05:57Z In the next build, whose whole run is under way (52235475807). The check is green ten times of ten with the repair and red ten times of ten without it on x86_64 (gh-52230874714); arm64 and the keyboard's own hundred rounds are still running.
- 2026-12-28T05:58Z gh-52232766751 (arm64), keyboard alone: a copy made late is lost 11 of 11 on the old renderer and 0 of 11 on the new; nothing slowed on the new, 0 lost of 100 (on the old this time also 0 of 100, after 1 of 24 before). gh-52230874714 (x86_64): pointer-leaves green 10 of 10 on the new pin, red 10 of 10 on the old.
- 2026-12-28T06:00Z gh-52230861939 (arm64): new pin, edit-menu green 10 of 10 (34 passes each), menu-blink 18 and menu-exit 22 once, clippy clean (node-host with the image's features; backend-rune), no log line. Old pin, pointer-leaves red 10 of 10 with the log line.
  - In 2 of those 10 old-pin rounds other checks were red too with nothing slowed: a paste put in nothing, or what had been copied before (copy-paste, and after the Tools button's Copy). Once, in one of them, a menu did not close after a press: not explained, not seen on the new pin.
  - Ready for landing: kit/t2293-lost-copy at e53fface4.
- 2026-12-28T06:00Z checked: The cause is known, or the check says enough at its next failure to find it: what the copy was at the moment of the paste, and whether the paste was asked for
- 2026-12-28T06:00Z checked: A person's copy in one window of an app is never lost when they click the app's other window right after it, shown by a check that copies and clicks without a pause
- 2026-12-28T06:25Z done

## Result

On main with the fifty-first build (31662a925), with the renderer's pin at the tag pin-2026-12-28c.

A copy from a menu was lost when the pointer left the menu at once, because it was sent with the number of the pointer's last move and not of the press. It is sent with the press now. A copy by the keyboard had the same gap and is repaired with it.

The check edit-menu.surface.pointer-leaves copies and leaves without a pause. It was red on the old pin and is green on both processor types.
