---
id: T410
title: Canvas on Linux: a window no longer takes the size it is given since the renderer update, and the fit fails silently
status: in-progress
owner: localization agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:58Z
---

## Goal

Since the renderer update (T042), a headless canvas window on Linux no longer takes the size the canvas gives it, and nothing says so.

Found by the weekly performance review (T389), which asked why one conformance group went from 30 s to 82 s:
- a window asked through the inspect interface to shrink does; asked to grow again, it never does, though the request answers true;
- after an entry opens, the fitted window is 528x400 where it was 528x288: something keeps it at least 400 pt tall;
- the canvas's stage fit then waits its full 2 s for the size, gives up silently and goes on, on each of about 16 requests. So the checks stay green, 50 s slower, with a window of a size nobody asked for.

Who pays: every agent canvas request that changes the stage, a design round's preview driven through the control interface, and the conformance group on both architectures. Not known yet: whether a real window on our compositor that asks to change its own size is affected too.

## Done when

- [ ] The cause named: which change of the renderer's port makes a growth or a small height not take, in the headless session and (checked, not assumed) on our compositor for an app that sets its window's size.
- [ ] Fixed where it belongs (our backend, or a patch for our fork handed to the coordinator), with a check that was first seen to fail: a window asked to grow, and to fit a small entry, has that size.
- [ ] The stage fit no longer fails silently: a fit that does not take is an error in the control interface's answer, and the conformance group asserts the fitted size.
- [ ] The conformance group's time is back near 30 s on the workflow, read from a run.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T03:58Z started
