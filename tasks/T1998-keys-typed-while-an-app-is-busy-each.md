---
id: T1998
title: Keys typed while an app is busy: each window waits for its own changes
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T07:34Z
parent: T1825
---

## Goal

What a person types while an app is still working is held, and goes in once the app's answer is drawn. The app's changes are counted by their number over all of its windows, not by which window they are for.

With two windows the count can be right while the wrong one of two changes is in. Found by reading, not seen.

Each change gets its own number, and the hold waits for all of them up to the answer's.

## Done when

- [ ] What a person types while an app is busy waits for that window's own changes, also when the app has two windows
- [ ] A check with two windows, seen failing first
