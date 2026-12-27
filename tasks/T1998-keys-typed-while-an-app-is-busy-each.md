---
id: T1998
title: Keys typed while an app is busy: each window waits for its own changes
status: done
owner: t1998-own-changes
area: kit
created: 2026-12-27
updated: 2026-12-27T21:21Z
parent: T1825
---

## Goal

What a person types while an app is still working is held, and goes in once the app's answer is drawn. The app's changes are counted by their number over all of its windows, not by which window they are for.

With two windows the count can be right while the wrong one of two changes is in. Found by reading, not seen.

Each change gets its own number, and the hold waits for all of them up to the answer's.

## Done when

- [x] What a person types while an app is busy waits for that window's own changes, also when the app has two windows
- [x] A check with two windows, seen failing first

## Log

- 2026-12-27T19:19Z assigned: t1998-own-changes
- 2026-12-27T19:20Z started
- 2026-12-27T19:22Z Read the code: a batch lands once every window it touched took its share, but busy.rs only counts landings, so a later batch can stand in for an earlier one. Plan sent to kit-coordinator; waiting for the answer. Not yet run.
- 2026-12-27T19:33Z Built and pushed (8cd70f6ec): a check several.*.held-order with a test hook, and the fix (each batch waited for by its number; a window that fails to open no longer keeps its batches). Hosted jobs started: faults and red run gh-52160376725, parts gh-52160387861 (arm64) and gh-52160398559 (x86_64), clippy gh-52160411324, key-to-picture timing gh-52160422011. No result yet.
- 2026-12-27T19:50Z The coordinator accepted the change for the forty-fifth. Added: the set of batches not applied is read from a poisoned lock too. On gone() for a window that never opened: besides its entry and share it only forgets records kept by the window's number (fast-core ask, popups, shape, material, name, sizes, first content, launch trace), which this window has none of or which are only its own; nothing tells the app anything or touches an open window. Waiting for the hosted jobs and for the forty-fourth on main.
- 2026-12-27T19:52Z Results at 8cd70f6ec, read from the logs. x86_64 (gh-52160398559) and arm64 (gh-52160387861): parts 293 PASS, 0 FAIL, 0 UNJUDGED; backend unit tests 102 passed; test-hooks test 3 of 3. Clippy x86_64 clean, with and without test-hooks (gh-52160411324). Main's sources under the new check: only several.sway.held-order and several.ours.held-order fail, 112 PASS (gh-52160376725); the four faults turned the unit cases red. One window, key to frame, median of ten rounds: 7.60 ms before, 7.65 after (gh-52160422011). The later commit 27e0406c1 has not been compiled yet.
- 2026-12-27T20:39Z Merged head a22787e86 (with the forty-fourth), x86_64 and arm64 (gh-52166361051, gh-52166372795), read from the logs: parts held-typing, several-windows, slow-press, password-call 188 PASS, 0 FAIL, 0 UNJUDGED on each; backend unit tests 105 passed; clippy clean with and without test-hooks. Not run on the merged head: answering, menu-blink, password, press-hold, several-surfaces, input-at-once (green at 8cd70f6ec), the full kit run and its eight shards, unit-rust, macOS. Ready for the forty-fifth.
- 2026-12-27T20:39Z checked: What a person types while an app is busy waits for that window's own changes, also when the app has two windows
- 2026-12-27T20:39Z checked: A check with two windows, seen failing first
- 2026-12-27T20:39Z Joined to the forty-fifth's tree. gh-52166361051 and gh-52166372795 on the merged head: 105 unit tests, 188 checks of the four parts that hold keys (held typing, several windows, slow press, password call), clippy with and without the test hooks: all green on both types.
- 2026-12-27T21:21Z done

## Result

On main with 95865a3af. A key typed while an app is busy waits for each change up to the app's answer, also when the app has several windows, and then goes where the person was typing. Not run on macOS by hand. The whole run 52170767696 was read job by job on both processor types and macOS.
