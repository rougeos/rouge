---
id: T2327
title: Renderer: the right button's press keeps its order with the window's activation
status: done
owner: t614-notch-title
area: kit
created: 2026-12-28
updated: 2026-12-29T06:04Z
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
- 2026-12-29T01:53Z The 69th's pin is made (asked in #17843): pin-2026-12-29a, 41ee00b6 on the fork's branch pin-69. It is pin-2026-12-28i with two commits on it, T2327's 135e97c8 and T1530's desktop setting that may be a color.
  - kit/pin-69 at 461ca9d0e5, on kit/joint-68's fbe57815e5: the pin, both patch files and notes, T2327's check and its entry for apps.
  - Running: the backend's tests, clippy and nineteen parts, arm64 gh-52428623874 and x86_64 gh-52428640152. The macOS build comes after them, in one whole run of the workflow.
- 2026-12-29T02:33Z The renderer's pin for the 69th (kit/pin-69, 461ca9d0e5) builds and passes on macOS: both jobs of run 52428752491 are green, on T1530's branch, which holds all of it. That run's red lines are T1530's own or the joint branch's, as T1530's agent read them. x86_64 was skipped there; two jobs of kit/pin-69 alone still run (gh-52428623874, gh-52428640152).
- 2026-12-29T02:41Z The pin's two jobs (kit/pin-69, 461ca9d0e5) both ended at the job's limit of 45 minutes, so they are red by time.
  - Finished before it, green on both processors: the backend's 145 tests, clippy, and 13 parts, first-click to several-windows.
  - arm64 also: launcher, held-typing, popup-typing. typing-item was red by my job's own fault: it did not put the compositor's test client where the part looks.
  - typing-item, show-in-files and web-view passed on arm64 in the whole run 52428752491, which has T1530 on top.
  - The six parts x86_64 did not reach run now: gh-52435009763.
- 2026-12-29T02:58Z The pin (461ca9d0e5) is joined into the desktop's 69th build. Its last six parts on x86_64 (gh-52435009763) are still to be read.
- 2026-12-29T03:01Z The pin for the 69th is proven: kit/pin-69 at 461ca9d0e5. The six parts that x86_64 had not reached are green (gh-52435009763: launcher, typing-item, held-typing, popup-typing, show-in-files, web-view). Handed in.
- 2026-12-29T03:03Z The pin is proven on x86_64 too: the last six parts are green (gh-52435009763). Joined into the desktop's 69th build with the accent on top.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:04Z done

## Result

A right press on a window behind brings it forward and is taken in its order. On main in 74d797e860.
