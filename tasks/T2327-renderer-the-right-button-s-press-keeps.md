---
id: T2327
title: Renderer: the right button's press keeps its order with the window's activation
status: in-progress
owner: t614-notch-title
area: kit
created: 2026-12-28
updated: 2026-12-29T01:48Z
parent: T2239
---

## Goal

On Linux the renderer keeps the order in which the compositor sent a press and the change of the active window for the left button alone.

An app that is busy and reads a right press late takes it for an ordinary one. In a web page the press that brings a window forward then reaches the page (found in T2239; not seen with a press as long as a hand's).

The same change for the right button, as a patch of ours. It goes with the next move of the renderer's pin, not with one of its own.

## Done when

- [x] A right press and its release sent at once to a window behind are taken as the press that brings it forward, in 20 of 20 rounds with a busy app; seen red without the patch

## Log

- 2026-12-29T00:19Z assigned: t614-notch-title
- 2026-12-29T00:51Z started
- 2026-12-29T00:53Z Written as a patch of ours on today's pin (pin-2026-12-28i), on kit/t2327-right-press: activating-press-every-button.patch.
  - The renderer kept the order of a press against the keyboard's coming in one place, for the left button. It now keeps it for each button apart, so the middle one is covered too.
  - first-click has a line of its own for it, late.secondary: 20 right presses sent with their release to a window behind, 15 of them to an app held still, and none may reach the page.
  - On a hosted runner now, first on today's pin (to be red), then with the patch: gh-52420588862.
- 2026-12-29T01:11Z Red without it and green with it (gh-52420588862, arm64, our compositor).
  - On today's pin: 15 of 20 right presses reached the page, each of the 15 made to an app held still. Nothing else in first-click is red.
  - With the patch: 0 of 20, three runs of three; 27 lines pass, none fails.
  - The renderer's commit is on the fork as t2327-right-press, 135e97c8, on pin-2026-12-28i. The pin has not moved.
  - x86_64 is running: gh-52422956823.
- 2026-12-29T01:11Z checked: A right press and its release sent at once to a window behind are taken as the press that brings it forward, in 20 of 20 rounds with a busy app; seen red without the patch
- 2026-12-29T01:48Z The same on x86_64 (gh-52422956823): 15 of 20 without the patch, 0 of 20 with it, 27 lines pass. Handed in: kit/t2327-right-press at 13d9688374, with the renderer's commit 135e97c8 on the fork's branch t2327-right-press. The two land together: without the pin's move the new line is red.
