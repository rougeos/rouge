---
id: T2165
title: Windows that come back: only those a person has seen
status: done
owner: t2165-seen-windows
area: kit
created: 2026-12-27
updated: 2026-12-27T23:55Z
parent: T426
---

## Goal

After a restart the apps come back that had a window open (D242).

A window that nobody ever saw counts too today: one that is very small, or that opened on a desktop the person did not visit. Its app would start at each sign-in with nobody seeing it.

So a window counts only if it was in sight once, at a size a person can use (50 by 50 points as a start).

## Done when

- [x] An app comes back after a restart only for a window that was in sight once in the session that ended, at a size a person can use
- [x] A window on another desktop that the person had seen comes back there as before
- [x] Seen in the headless check with a window that never was in sight and one that is very small, each red without the rule
- [x] restoring-apps.md says the rule

## Log

- 2026-12-27T20:24Z assigned: t2165-seen-windows
- 2026-12-27T20:24Z started
- 2026-12-27T20:30Z Built on kit/t2165-seen-windows (101849714): a window counts once it was in sight at 50 by 50 points.
  - Hosted trial gh-52167174937 is running: the restore steps, unit tests, clippy, and seven faults.
- 2026-12-27T21:23Z Hosted trial gh-52170336946 green: the restore steps 130/0 and 169/0, unit tests 490/0, clippy clean, all seven faults red.
  - Merged main (52e464503); the desktop workflow with x86_64 is started.
- 2026-12-27T21:37Z Desktop workflow run 52173637392 green on both types (52e464503): all 16 parts, unit tests and clippy, scanout, portal, touchpad.
  - The restore step: 85.7 s before (main's run 52166187560), 95.1 s after (x86_64 94.8 s); the check's table says 95 now.
  - There is no minimize in the compositor yet, so 'seen and then minimized' is not checked.
- 2026-12-27T21:37Z checked: An app comes back after a restart only for a window that was in sight once in the session that ended, at a size a person can use
- 2026-12-27T21:37Z checked: A window on another desktop that the person had seen comes back there as before
- 2026-12-27T21:37Z checked: Seen in the headless check with a window that never was in sight and one that is very small, each red without the rule
- 2026-12-27T21:37Z checked: restoring-apps.md says the rule
- 2026-12-27T23:55Z done

## Result

On main with f92f43261. An app comes back after a restart only for a window that has been in sight once, at a size a person can use.
The check of apps that open again had hidden one window wholly behind another; it now waits until each window has been seen, and passed eight rounds of eight.
Not tried: a real screen, two screens. The whole run 52187839185 was read job by job on both processor types and macOS, with none red.
