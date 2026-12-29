---
id: T2589
title: Desktop — Keep a new Files window from completely covering another window
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:08Z
parent: T1709
---

## Goal

On image 24 with desktop 68, a new Documents window covered the entire Home window. The person cannot get back to Home by clicking its title bar.

On a 2560 × 1440 desktop, leave Home at 680 × 360 near the center, with its top left at about (822, 405). Keep a 980 × 600 Documents window in front, lower and farther right. Choose New Window from the launcher. Close the new window and repeat from the shortcut list.

Both times the new 980 × 600 window began at Home’s top left and hid it completely. The original Documents window retained its selection. Files supplies placement IDs and sizes. The desktop chooses the position.

## Done when

- [x] Reproduce the shared corner with a small window and a larger new one. Check both a new placement and reuse of the last closed window’s placement.
- [x] When space permits, keep a way to reach the earlier window by its title bar. Preserve deliberate placements at sign-in. Verify the change on both desktop architectures and share the result with Apps.

## Log

- 2026-12-29T10:46Z assigned: t2589-placement
- 2026-12-29T10:50Z started
- 2026-12-29T10:50Z Written on a2ac14fac6: uncovered.rs steps a new or borrowed place aside; steps/covered.py. Read from the code: the cascade gives a step that a moved or restored window no longer holds. Hosted runs next.
- 2026-12-29T12:37Z Handed in: kit/t2589-placement 177bea826d, from a2ac14fac6.
  - Green: 724 unit tests and 746 compositor lines on arm64 (gh-52519670073) and x86_64 (gh-52519684350).
  - The fault reproduces with the stepping taken out, and the sign-in line is seen red (gh-52519655332).
  - Open: three lines of steps/covered.py did not catch the fault put back for them (two earlier windows, one that buries nothing, after the dock grew).
- 2026-12-29T12:41Z Read by the coordinator and joined to the 72nd build (kit/t2589-placement, 177bea826d).
  - A window that opens steps aside by the smallest step that leaves each earlier title bar something to press. Windows that come back at a sign-in stay where they were; that check was seen red without the rule.
  - 724 unit tests and 746 check lines on both processors, none red.
  - Three lines of the new check would not notice their own fault (two earlier windows; a window that hides nothing; after the dock grew). The first two have unit tests. Known and left.
- 2026-12-29T12:41Z assigned: kit-coordinator
- 2026-12-29T13:17Z In the 72nd's first desktop run one check was red in both renderers: it counted on a large window opening right over a small one, which now steps aside. The check lays its window there itself; the program is as it was.
- 2026-12-29T13:38Z The framework's run of the 72nd found a fault in it, and it is repaired (17fd6ce3d4).
  - An app that replaces a window by a new one of the same name shows both for a moment. The new one stepped aside from the one it replaced, 32 pixels down. It now takes that place exactly.
  - Another app's window, or one that stays, is stepped aside from as before.
  - Two checks that counted on a window opening right over another arrange that themselves now.
- 2026-12-29T14:08Z checked: Reproduce the shared corner with a small window and a larger new one. Check both a new placement and reuse of the last closed window’s placement.
- 2026-12-29T14:08Z checked: When space permits, keep a way to reach the earlier window by its title bar. Preserve deliberate placements at sign-in. Verify the change on both desktop architectures and share the result with Apps.
- 2026-12-29T14:08Z done

## Result

On main with the 72nd desktop build (5d1470103d). A window that opens steps aside by the smallest step that leaves each earlier title bar something to press.
A window that replaces another of the same name stands exactly where that one was; that fault was found by the build's own run and repaired before it landed.
