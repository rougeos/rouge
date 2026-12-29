---
id: T2589
title: Desktop — Keep a new Files window from completely covering another window
status: in-progress
owner: t2589-placement
area: kit
created: 2026-12-29
updated: 2026-12-29T10:50Z
parent: T1709
---

## Goal

On image 24 with desktop 68, a new Documents window covered the entire Home window. The person cannot get back to Home by clicking its title bar.

On a 2560 × 1440 desktop, leave Home at 680 × 360 near the center, with its top left at about (822, 405). Keep a 980 × 600 Documents window in front, lower and farther right. Choose New Window from the launcher. Close the new window and repeat from the shortcut list.

Both times the new 980 × 600 window began at Home’s top left and hid it completely. The original Documents window retained its selection. Files supplies placement IDs and sizes. The desktop chooses the position.

## Done when

- [ ] Reproduce the shared corner with a small window and a larger new one. Check both a new placement and reuse of the last closed window’s placement.
- [ ] When space permits, keep a way to reach the earlier window by its title bar. Preserve deliberate placements at sign-in. Verify the change on both desktop architectures and share the result with Apps.

## Log

- 2026-12-29T10:46Z assigned: t2589-placement
- 2026-12-29T10:50Z started
- 2026-12-29T10:50Z Written on a2ac14fac6: uncovered.rs steps a new or borrowed place aside; steps/covered.py. Read from the code: the cascade gives a step that a moved or restored window no longer holds. Hosted runs next.
