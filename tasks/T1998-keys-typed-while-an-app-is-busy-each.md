---
id: T1998
title: Keys typed while an app is busy: each window waits for its own changes
status: in-progress
owner: t1998-own-changes
area: kit
created: 2026-12-27
updated: 2026-12-27T19:33Z
parent: T1825
---

## Goal

What a person types while an app is still working is held, and goes in once the app's answer is drawn. The app's changes are counted by their number over all of its windows, not by which window they are for.

With two windows the count can be right while the wrong one of two changes is in. Found by reading, not seen.

Each change gets its own number, and the hold waits for all of them up to the answer's.

## Done when

- [ ] What a person types while an app is busy waits for that window's own changes, also when the app has two windows
- [ ] A check with two windows, seen failing first

## Log

- 2026-12-27T19:19Z assigned: t1998-own-changes
- 2026-12-27T19:20Z started
- 2026-12-27T19:22Z Read the code: a batch lands once every window it touched took its share, but busy.rs only counts landings, so a later batch can stand in for an earlier one. Plan sent to kit-coordinator; waiting for the answer. Not yet run.
- 2026-12-27T19:33Z Built and pushed (8cd70f6ec): a check several.*.held-order with a test hook, and the fix (each batch waited for by its number; a window that fails to open no longer keeps its batches). Hosted jobs started: faults and red run gh-52160376725, parts gh-52160387861 (arm64) and gh-52160398559 (x86_64), clippy gh-52160411324, key-to-picture timing gh-52160422011. No result yet.
