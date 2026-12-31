---
id: T2181
title: Settings — Distinguish an unchanged notification answer from a refresh timeout
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:01Z
parent: T1743
---

## Goal

The Kit candidate in T1744 now reports whether refresh reached a reading from after the call. Use that result in the private T2178 Settings caller. Verify whether a delayed or uncertain reply can still offer the old switch. Keep the current design untouched.

Use only generated input and record only timing and outcome counts. Preserve the separate installation and first-start checks. No answer lists or identities in logs.

## Done when

- [x] Compare a refresh that confirmed the same value with one that expired, a failed reading and an unavailable service. After timeout, ensure the old switch stays inactive until a fresh reading can be established.
- [x] Check a delayed revision notice, an uncertain save with and without a late commit, and an explicit Try Again. Send each press at most once. State any remaining gap with the updated Kit candidate.

## Log

- 2026-12-27T19:55Z reworded the title; it was: Settings — Keep Try Again honest when the notification service takes too long
- 2026-12-27T19:55Z started
- 2026-12-27T19:56Z Kit reports whether refresh completed a new Read. A current reading may still be unavailable, and a Save does not expose its automatic reread result.
  - I will keep the prior press retired on timeout, compare both revision notice orders, and explicitly refresh after a lost reply without repeating the Save.
- 2026-12-27T19:59Z I kept the installation and first-start checks unchanged. The private caller now asks for a confirmed refresh after an uncertain Save and keeps the switch inactive after expiry.
  - I am testing both notice orders, including a Read whose service samples only after a second change.
- 2026-12-27T19:59Z The first guarded replay passed. An unchanged reading confirmed immediately. The two expiry cases took about two seconds each. Both failed and unavailable readings completed with isCurrent true but left no press.
  - Kit withheld a superseded answer when the revision notice arrived first. With the notice delayed, an earlier sample could briefly be offered. A service sampling after the change delivered the latest directly.
- 2026-12-27T19:59Z checked: Compare a refresh that confirmed the same value with one that expired, a failed reading and an unavailable service. After timeout, ensure the old switch stays inactive until a fresh reading can be established.
- 2026-12-27T20:00Z The paired control confirmed the same result twice before a lost Save either never committed or committed late. A separate press before the notice carried its original revision and the service refused it as changed. Four deliberate presses produced four Settings Saves, with no retries.
  - A fresh read cannot rule out later commitment. The trial requires a confirmed Try Again after timeout and preserves installation and first-start checks. Generated service timings only. No app or Kit changes.
- 2026-12-27T20:00Z checked: Check a delayed revision notice, an uncertain save with and without a late commit, and an explicit Try Again. Send each press at most once. State any remaining gap with the updated Kit candidate.
- 2026-12-27T20:01Z I reviewed the caller and repeated the trial on c269220a5. The two expirations took 2005 and 2002 ms and kept the switch inactive. Four deliberate presses sent four saves with no repeats.
  - The service could still commit after two fresh reads. The next deliberate edit with an old revision was refused. No installed service or UI was exercised.
- 2026-12-27T20:01Z done

## Result

The private caller withheld the switch after both timeouts. A completed read still needs a usable answer and the current installation.
A delayed change can briefly leave an old choice visible. Save checks its revision and refuses the stale edit. T1743 keeps the installed check.
