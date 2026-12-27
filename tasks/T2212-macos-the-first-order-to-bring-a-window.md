---
id: T2212
title: macOS: the first order to bring a window forward was lost once
status: in-progress
owner: t2210-first-click
area: kit
created: 2026-12-27
updated: 2026-12-27T21:47Z
---

## Goal

On `main`, run 52173373899, the check `os.mac.several.front` was red once in some 250 runs: two windows of one app had just opened, the app asked for the one behind to come forward, and in five seconds it did not. The same order a moment later worked.

## Done when

- [ ] How often it happens, by a hosted macOS job that repeats the check's beginning, and the cause with its proof
- [ ] The repair, or the check's own mistake mended; the same number of repeats without one red

## Log

- 2026-12-27T21:44Z assigned: t2210-first-click
- 2026-12-27T21:44Z started
- 2026-12-27T21:46Z Read the path of bringForward. It is dropped silently when the app records the window as already having the keyboard (window_in_use), which follows key-window events and not what is in front on screen. Not proven that this is what happened. Plan sent to kit-coordinator: add trace, repeat the check's beginning on a hosted Mac.
- 2026-12-27T21:47Z Commit 957b0cef8 (trace only) on kit/t2212-forward. Hosted macOS job gh-52176446618 repeats the check's beginning for about 40 minutes and counts, per repeat, whether the order was skipped or overtaken.
