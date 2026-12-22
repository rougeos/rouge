---
id: T350
title: Windows: kit names the smallest size itself, so a small window opens as asked on any renderer
status: done
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:15Z
---

## Goal

A window that asks for a size below the renderer's built-in minimum must open at the size it asked for, on any renderer pin.

Found while porting the renderer (T042): when an app declares no smallest size, kit passes none, and the renderer's own default minimum (420 by 400) applies. Today's pin opens a 400 by 300 window at 400 by 300 anyway, below the minimum it declares; upstream's new windowing code holds the window to the minimum, so the same app opens at 420 by 400.

So a number that lives in the renderer decides an app's window size, which kit's own interface never names.

The coordinator's design: kit always passes a minimum of its own. The app's declared smallest size when there is one; otherwise kit's default (written in kit, documented), lowered on each axis to the size the window asks for, so that a small window opens as asked and cannot be made smaller than it opened.

## Done when

- [x] A behaviour check, written first: a window asking for less than the default minimum, with none declared, opens at the size it asked for and is not made smaller by a resize; a window with a declared smallest size keeps it; seen to pass on today's pin, and at the port's pin by the port agent
- [x] The rule is in kit's backend with the default named in kit, and in the docs where minSize is described
- [ ] Landed on main; the port needs no special case for it

## Log

- 2026-12-21T13:41Z started
- 2026-12-21T13:45Z The check (part min-size, kit/t350-min-size at 4f2f6f30) at today's pin, without the kit change (remote run 20261221-134210-5e76): - The opening half passes in all three cases (400x300, 600x500, 400x300). - The resize half fails in all three: sway's resize set to 200x150 gives 200x150, even with a declared 360x280 that the renderer is given. - At the port's pin (the port agent's run): small opens at 420x400, and the resize half fails the same way. - Reading: resize set is the compositor's own command, and sway applies it without the client's minimum (only its own floating minimum). Kit has no call by which an app resizes its own window. Trying a user resize by pointer next, which sway holds to the client's minimum.
- 2026-12-21T13:53Z The check now resizes as a person does: the logo key held and the pointer dragged, which sway holds to the window's stated minimum. A compositor's own resize set is held by no client's minimum, on any pin, and an app has no call to resize its own window. - Today's pin, without the kit change (remote 20261221-135125-d770): small FAILS on the resize half (opens 400x300, a user resize grows it to 420x400, the renderer's default); default and declared PASS. - With the kit change (remote 20261221-135145-eb7e): all three PASS; kit-core's min-size unit test passes. - The change: kit_core::backend::DEFAULT_MIN_SIZE (420x400) and window_min_size(declared, opens_at); backend-rune always gives the renderer that minimum. Docs: shell-surfaces.md, environment.md, the launcher's declaration comment. - kit/t350-min-size at 07255a49, workflow run 50815610157. The port agent is asked to run the check at the port's pin.
- 2026-12-21T13:56Z At the port's pin 43560130 (the port agent, remote 20261221-135255-8b9e): - the check alone (e4ed9f3c): small FAILS on both halves (opens 420x400 and stays there); default and declared PASS; - with the kit change (1ea120ad): all three PASS.
- 2026-12-21T13:56Z checked: A behaviour check, written first: a window asking for less than the default minimum, with none declared, opens at the size it asked for and is not made smaller by a resize; a window with a declared smallest size keeps it; seen to pass on today's pin, and at the port's pin by the port agent
- 2026-12-21T13:56Z checked: The rule is in kit's backend with the default named in kit, and in the docs where minSize is described
- 2026-12-21T14:26Z Workflow run 50815610157 on 07255a49 passed: arm64 build, unit-pictures, conformance, both behaviour shards (min-size in shard 2), the partition check, and the macOS compile. x86_64 was not planned for this branch (nothing architecture-specific changed).
- 2026-12-21T14:26Z Landed on main as dd3531ac (branch head 07255a49, run 50815610157 green on arm64 with the macOS compile; code read by the coordinator). The check resizes as a person does (a held key and a drag), since a compositor's own resize command is held by no window's minimum; kit has no call by which an app resizes its own window, so there was nothing to clamp. At the port's pin the check fails without the change and passes with it.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
Kit always gives a window a minimum size: the app's minSize, or else 420 by 400, lowered to the size the window opens at. On main as dd3531ac.
window_min_size.py fails without the change and passes with it.
The port's gate passes with no special case.
