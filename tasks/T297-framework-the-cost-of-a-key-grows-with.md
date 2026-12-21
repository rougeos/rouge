---
id: T297
title: Framework: the cost of a key grows with the window's node count; make a commit cost what changed
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-21T04:57Z
---

## Goal

Found by T293 (2026-12-21): the cost of one typed key grows with everything the window holds, not with what changed.

Measured in the macOS test VM, the Tasks app with a long task selected (13,524 renderer nodes, of which a key changes about 70):
- 10.9 ms of frame work a key at the median, 17 worst;
- the renderer's own split: view 4.1, commit 10.0, layout 0.2, text 0.1, paint 3.9, apply 1.5 ms. On Linux the same shape: 8.4 ms, of which 2.7 ms is our view.

Where it goes: the renderer's commit walks every reused node, and a memo hit beside the changed path walks every memo nested inside it.

T293 fixes the app's side (far fewer nodes).

This task is the framework's side: a change in our fork of the renderer so that a commit costs what changed, with a check that typing in a field beside 400 list items costs about the same per key as beside none.

## Done when

- [ ] The check 'typing beside 400 items costs about the same as beside none' exists, fails before and passes after
- [ ] Per-key frame work in the long case, before and after, on Linux and macOS
