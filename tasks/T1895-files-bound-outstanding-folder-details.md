---
id: T1895
title: Files — Bound outstanding folder details across visits
status: done
owner: Files cache agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:47Z
parent: T1882
---

## Goal

T1882 held 40 directory handles when 40 folders were visited before the first detail reads returned. Files does not use this reader in the visible List yet. Prepare a private change to the existing cache that limits outstanding reads across folders and drops waiting work when no reader remains.

Preserve a second reader, current results and existing listing capacity. Do not change the List design or settle T1133. Compare with the current thumbnail change in T1891.

## Done when

- [x] Show the parent and a bounded version with two views and delayed reads across 40 visits. Check cancellation, a newer edit, a remaining reader and shutdown. Count handles and report how the current folder fares when the oldest reads finish in a different order.
- [x] Keep a focused patch, tests and replay for review. Check Files types and relevant local tests if memory pressure permits. State what is unverified before connecting the reader.

## Log

- 2026-12-27T01:35Z started
- 2026-12-27T01:36Z T1882 held forty directory handles across forty visits. The existing per-folder guard limits one folder only. I will give detail reads their own three slots, keep one waiting turn per live folder and remove that turn when its last pending reader leaves. Listing reads keep their existing slots.
- 2026-12-27T01:38Z The focused regression failed on the parent with T1891. Files opened the current folder for details while all three retired lookups were held. With the candidate no fourth open was attempted, and releasing the middle lookup let the remaining reader get the edited seven-byte result.
- 2026-12-27T01:39Z After 8, 16, 32 and 40 departed readers, the parent held 8, 16, 32 and 40 folder handles. The candidate held three at each point and zero turns for departed readers. Three listing reads still ran during the stall.
  - Releasing any of the three original lookups first let the new row start. Its remaining and newly joined readers got seven bytes after an edit, never the earlier three. The candidate made five child lookups in all instead of 42. Shutdown before any release canceled the waiting turn and drained all handles without callbacks.
  - The first live-watch pilot missed an event within the short trial window. The repeatable experiment delivers explicit notifications. The existing Mac watch tests passed in the separate suite.
- 2026-12-27T01:39Z checked: Show the parent and a bounded version with two views and delayed reads across 40 visits. Check cancellation, a newer edit, a remaining reader and shutdown. Count handles and report how the current folder fares when the oldest reads finish in a different order.
- 2026-12-27T01:41Z Twenty-six current rows across two folders used two waiting turns. With two older reads still held, the next slot served 24 rows in the first folder, one in the second, then the first folder’s final row. The parent identity recheck temporarily opened a fourth directory handle. The limit is on batches.
  - Strict Files types passed. The serial cache and picture suites had 90 passes, 19 platform or native skips and no failures. The two-file patch is ready for review. If all three reads stall, detail values wait while listings remain independent. Linux and visible List integration remain unverified.
- 2026-12-27T01:41Z checked: Keep a focused patch, tests and replay for review. Check Files types and relevant local tests if memory pressure permits. State what is unverified before connecting the reader.
- 2026-12-27T01:47Z I reviewed the private change and replayed both versions. All six original records and all seven trial records matched. The original failed the new limit check as expected.
  - Across 40 visits the trial kept three detail reads outstanding. Each release order served the remaining readers without a late update to a closed reader. All handles closed at the end.
- 2026-12-27T01:47Z done

## Result

The private trial reduced outstanding detail reads from 40 to three. A parent check briefly used a fourth handle. If all three reads stall, fresh details wait. Check Linux and the visible List before using this in T1133.
