---
id: T1466
title: Files — Keep a displayed size current as two readers come and go
status: done
owner: Files details agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:23Z
parent: T1133
---

## Goal

T1403 identified stale values in a trial full sort. Check the existing visible row subscription separately. Trace a watched edit and a new subscription to the same visible row while a prior stat is pending.

## Done when

- [x] Use generated real entries and deterministic delayed replies. Check removal and return of the last subscriber while a read is in flight, edits to a single displayed name and directory replacement. A late answer cannot republish the previous value over the new one.
- [x] Distinguish the existing promises from the experimental full sort and unobserved edits through other links. Report the smallest reproduction of any gap before changing production code. No preview changes.

## Log

- 2026-12-24T13:18Z started
- 2026-12-24T13:19Z The existing tests cover leaving one reader attached and replacing all readers with a disjoint set. I will delay a completed stat across the last reader leaving and returning to the same name, including with another row still observed.
  - I will capture the real watch event and each size and date delivered before and after the delayed reply.
- 2026-12-24T13:21Z Five initial trials with real directory watches delivered the expected final size and modification date. A seven-byte result and a later 31-byte result were each delayed until the next edit was observed.
  - The replacement directory kept the file name. The old listing returned no details and the new one delivered 43 bytes. I am repeating with and without the last edit.
- 2026-12-24T13:21Z At 34484d78f all 100 arm64 macOS trials passed with 390 lookups and 200 delayed replies. Each new reader got exactly the current size and modification date.
  - The last reader left before or after an observed edit, a second reader joined during an unfinished lookup, or a sibling remained. Replacing the directory retired the old listing even with matching names.
  - One lookup ran at a time. No callbacks reached departed readers. No handles, watches or lookups remained after close.
- 2026-12-24T13:21Z The initial repetition detected a queued fixture creation event for the untouched sibling. Waiting for fixture setup before opening the watch left zero sibling events across the recorded runs.
  - The production subscription keeps watching while attached. T1403 dropped earlier readers to sort a full directory. This trial makes no claim about edits through another link which the watch misses, Linux, or a drawn row.
  - No production or preview changes. The replay and captured events are ready for review.
- 2026-12-24T13:21Z checked: Use generated real entries and deterministic delayed replies. Check removal and return of the last subscriber while a read is in flight, edits to a single displayed name and directory replacement. A late answer cannot republish the previous value over the new one.
- 2026-12-24T13:21Z checked: Distinguish the existing promises from the experimental full sort and unobserved edits through other links. Report the smallest reproduction of any gap before changing production code. No preview changes.
- 2026-12-24T13:21Z blocked: Ready for Apps review of the delayed file details trial.
- 2026-12-24T13:23Z unblocked
- 2026-12-24T13:23Z Verified the saved evidence and repeated ten trials at the original revision and another ten at efb00ccaa after the thumbnail changes. Each round saw 39 lookups, 20 delayed replies, no late callbacks and no open handles on close.
- 2026-12-24T13:23Z done

## Result

All 100 original trials and both fresh rounds delivered the current size and modification date to the returning reader. This covers observed changes on macOS arm64. It does not cover a missed watch event or sorting every row.
