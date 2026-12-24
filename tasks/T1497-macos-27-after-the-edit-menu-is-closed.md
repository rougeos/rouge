---
id: T1497
title: macOS 27: after the Edit menu is closed with Escape, nothing has the focus, now and then
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T20:37Z
parent: T1034
---

## Goal

On macOS 27 the check `edit-menu.mac.no-field` failed in two of about twenty runs (51525934625 and 51654897992). It never failed on the other macOS.

It is the first check after the window opens. The Edit menu in the app's own menu bar is opened with nothing focused and closed with Escape. What opened it should then have the focus, and nothing has. Every later check of the same runs passes.

Not known: whether the window was not the active one yet, which would be the test's start, or whether the focus is lost, which a person would notice as a keyboard that does nothing after Escape.

The macOS 27 job decides no run today. This is to be settled before it does.

## Done when

- [ ] The check prints whether its window was the active one when the menu closed, and the cause is known from a run in which it failed
- [ ] The fault is repaired, or the test begins only once its window is active; ten runs in a row on macOS 27 pass

## Log

- 2026-12-24T20:34Z Kit coordinator: also on macOS 27, to look at in the same go: scroll.mac-flick.glides-reduced-motion could not be judged in two runs in a row (51653501697 and 51657808868). The movements the test sends reach the window 0.2 and 0.8 ms apart, which holds no speed. The Edit menu's check passed in both.
- 2026-12-24T20:37Z Kit coordinator: edit-menu.mac.no-field failed in two more runs on macOS 27 (51656213963 and 51658190825), the same way: nothing has the focus after the menu is closed. That is four runs now. It passed in main's run and in the thirteenth's.
