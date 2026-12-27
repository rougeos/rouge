---
id: T2181
title: Settings — Distinguish an unchanged notification answer from a refresh timeout
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:55Z
parent: T1743
---

## Goal

The Kit candidate in T1744 now reports whether refresh reached a reading from after the call. Use that result in the private T2178 Settings caller. Verify whether a delayed or uncertain reply can still offer the old switch. Keep the current design untouched.

Use only generated input and record only timing and outcome counts. Preserve the separate installation and first-start checks. No answer lists or identities in logs.

## Done when

- [ ] Compare a refresh that confirmed the same value with one that expired, a failed reading and an unavailable service. After timeout, ensure the old switch stays inactive until a fresh reading can be established.
- [ ] Check a delayed revision notice, an uncertain save with and without a late commit, and an explicit Try Again. Send each press at most once. State any remaining gap with the updated Kit candidate.

## Log

- 2026-12-27T19:55Z reworded the title; it was: Settings — Keep Try Again honest when the notification service takes too long
