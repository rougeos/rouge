---
id: T350
title: Windows: kit names the smallest size itself, so a small window opens as asked on any renderer
status: in-progress
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-21T13:41Z
---

## Goal

A window that asks for a size below the renderer's built-in minimum must open at the size it asked for, on any renderer pin.

Found while porting the renderer (T042): when an app declares no smallest size, kit passes none, and the renderer's own default minimum (420 by 400) applies. Today's pin opens a 400 by 300 window at 400 by 300 anyway, below the minimum it declares; upstream's new windowing code holds the window to the minimum, so the same app opens at 420 by 400.

So a number that lives in the renderer decides an app's window size, which kit's own interface never names.

The coordinator's design: kit always passes a minimum of its own. The app's declared smallest size when there is one; otherwise kit's default (written in kit, documented), lowered on each axis to the size the window asks for, so that a small window opens as asked and cannot be made smaller than it opened.

## Done when

- [ ] A behaviour check, written first: a window asking for less than the default minimum, with none declared, opens at the size it asked for and is not made smaller by a resize; a window with a declared smallest size keeps it; seen to pass on today's pin, and at the port's pin by the port agent
- [ ] The rule is in kit's backend with the default named in kit, and in the docs where minSize is described
- [ ] Landed on main; the port needs no special case for it

## Log

- 2026-12-21T13:41Z started
