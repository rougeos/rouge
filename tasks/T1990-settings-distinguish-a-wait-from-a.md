---
id: T1990
title: Settings — Distinguish a wait from a refused or unfinished account change
status: done
owner: Settings answers reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:09Z
parent: T498
---

## Goal

Check how Settings should present the account service’s replies when an edit must wait or a removal has begun. Keep feedback with the original account and form.

Use only generated replies and a simulated clock in a private trial. No secrets, real accounts, service calls or design changes.

## Done when

- [x] Compare a refusal with a wait, a check that was too early, an unavailable service, a lost answer and a removal that has only begun. Cover a later selection and two readers.
- [x] Check the result against the Kit and OS descriptions and repeat the examples. Keep open decisions and unverified behavior explicit.

## Log

- 2026-12-27T07:03Z started: Compare declared Settings replies using a simulated clock and two readers. Use generated state only, with no service or account operations.
- 2026-12-27T07:04Z Kit makes wrong and early separate refusal reasons with optional seconds. The OS says early means no check was made. The file has no wait deadline, and the Kit answer may arrive after a reread.
  - A successful RemoveOwn reply means removal has begun. I will keep that apart from a completed removal of another person and from an unknown outcome.
- 2026-12-27T07:05Z First run with two readers and a fake clock showed 3 seconds left on reopening after 2.7 seconds of a 5-second wait. Restarting the original duration would have shown 5.
  - An account-and-revision comparison alone would have delivered four stale replies on returning to the same row. The visit check rejected all four. A simulated 1.6-second list refresh showed why seconds at receipt are only an estimate.
- 2026-12-27T07:07Z Two active readers saw the same simulated wait sampled one second apart. Applying replies in arrival order raised the displayed count from 3 to 4 and still showed 2 at the assumed end.
  - The duration has no sampling time or sequence. The model cannot infer an exact shared deadline. Keeping the hint across form visits was a trial choice. A fresh process reading only the list had no hint.
- 2026-12-27T07:07Z checked: Compare a refusal with a wait, a check that was too early, an unavailable service, a lost answer and a removal that has only begun. Cover a later selection and two readers.
- 2026-12-27T07:07Z Two runs of bash build/t1990/replay matched across 28 generated pending markers. No timer or list event started another. A lost answer remained unknown after a newer revision and a missing row supplied no proof of removal.
  - The same done shape meant begun for RemoveOwn and ordinary completion for Remove. The notes identify the draft Kit and OS descriptions. No service calls or account operations ran.
- 2026-12-27T07:09Z I repeated all 28 generated events and compared them with Kit’s draft and OS T1813. OS and Kit confirmed that a wait is approximate. Neither offers a sample time or an ordering of replies. Both suggested using the latest press for a shared estimate.
  - In an independent comparison the oldest reply could no longer move the estimate from three seconds to four. The unrelated delay while Kit refreshes the list can still leave two seconds on screen at the simulated deadline. No automatic action followed. Sharing a wait across visits remains a trial choice. No real accounts or services were used.
- 2026-12-27T07:09Z checked: Check the result against the Kit and OS descriptions and repeat the examples. Keep open decisions and unverified behavior explicit.
- 2026-12-27T07:09Z done

## Result

An early reply means no check took place. A duration supports an approximate wait. Another visit cannot inherit a refusal or a completion. Removal of one’s own account has only begun when the service answers.
The trial leaves interface wording, sharing across forms and persistence open.
