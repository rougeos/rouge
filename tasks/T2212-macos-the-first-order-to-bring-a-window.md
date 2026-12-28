---
id: T2212
title: macOS: the first order to bring a window forward was lost once
status: done
owner: t2210-first-click
area: kit
created: 2026-12-27
updated: 2026-12-27T23:55Z
---

## Goal

On `main`, run 52173373899, the check `os.mac.several.front` was red once in some 250 runs: two windows of one app had just opened, the app asked for the one behind to come forward, and in five seconds it did not. The same order a moment later worked.

## Done when

- [x] How often it happens, by a hosted macOS job that repeats the check's beginning, and the cause with its proof
- [x] The repair, or the check's own mistake mended; the same number of repeats without one red

## Log

- 2026-12-27T21:44Z assigned: t2210-first-click
- 2026-12-27T21:44Z started
- 2026-12-27T21:46Z Read the path of bringForward. It is dropped silently when the app records the window as already having the keyboard (window_in_use), which follows key-window events and not what is in front on screen. Not proven that this is what happened. Plan sent to kit-coordinator: add trace, repeat the check's beginning on a hosted Mac.
- 2026-12-27T21:47Z Commit 957b0cef8 (trace only) on kit/t2212-forward. Hosted macOS job gh-52176446618 repeats the check's beginning for about 40 minutes and counts, per repeat, whether the order was skipped or overtaken.
- 2026-12-27T22:23Z Cause found: job gh-52176446618 did the check's beginning 1500 times, and 149 did not come forward. In all 149 the order was skipped because window 'a' was still recorded as having the keyboard; none in the 1351 that worked. The renderer queues a window's loss of the keyboard for its next frame. Repair (macOS always runs the order) committed as a645af6b6 with a change note; being checked.
- 2026-12-27T22:33Z The cause is proven: 149 of 1,500 orders lost, each while the window was still written down as having the keyboard. The repair is read and joined in the forty-sixth's tree; its own repeat run is still going.
- 2026-12-27T22:55Z Checked, ready to land: kit/t2212-forward at c17d83313.
  - kit run 52180715549 passed; os.mac.several all 8 PASS on macOS 15.
  - job gh-52180697503: 1500 repeats of the beginning, 1500 came forward, 0 did not (before: 149 of 1500 did not). In 481 of them 'a' was still recorded as in use, which would have lost the order before.
  - with a window made to never hear it lost the keyboard: front green with the repair, red ('1 b': false) without it.
- 2026-12-27T22:55Z checked: How often it happens, by a hosted macOS job that repeats the check's beginning, and the cause with its proof
- 2026-12-27T22:55Z checked: The repair, or the check's own mistake mended; the same number of repeats without one red
- 2026-12-27T23:04Z Its own proof is through: 1,500 of 1,500 orders came forward, in 481 of them the old condition would have lost the order. With the order of events forced, the check is red without the repair and green with it.
- 2026-12-27T23:55Z done

## Result

On main with f92f43261. On macOS an order to bring a window forward is always given; 1,500 tries of 1,500 worked, where 149 were lost before. The whole run 52187839185 was read job by job on both processor types and macOS, with none red.
