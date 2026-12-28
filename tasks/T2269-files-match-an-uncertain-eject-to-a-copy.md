---
id: T2269
title: Files — Match an uncertain eject to a copy when Files missed the closing event
status: done
owner: apps-disk-history
area: apps
created: 2026-12-28
updated: 2026-12-28T01:30Z
parent: T2031
---

## Goal

T2237 could identify a copy affected by an uncertain eject only after seeing the destination volume start to close. Files may have been closed at that moment.

Read the OS disk record and producer on the T2034 candidate at 29d347749. Compare two copies to same-named disks, a reader that stayed attached across openings and a copy to the same relative path. Use only generated data.

Determine whether Files can attribute an unconfirmed write after relaunch if the only observations are the destination at dispatch and the final disk record. Leave any storage choice and all design decisions open.

## Done when

- [x] Show which fields survive the missed event, including any history bound. Compare a changed attachment and a new opening on the same attachment. Distinguish exact attribution, possible impact and no evidence.
- [x] Give a repeatable example of the limit or the correct match. Report the smallest missing fact, if any, and where it would be available. Never repeat a copy or claim a drive is safe.

## Log

- 2026-12-28T01:25Z started
- 2026-12-28T01:26Z The final record lists all visible volume labels, including volumes closed before eject. It carries no opening. Each list retains at most 20 entries and a later eject replaces the previous one for that attachment.
  - A pair of histories can keep both the initial destination identifiers and the final counters equal while changing which opening was closed.
- 2026-12-28T01:27Z The two traces use same-named destinations and the same relative file. First one reader finishes ejecting and reopens, then both readers eject. Changing which one reopened leaves the same final attachment, volume, eject and state numbers.
  - The uncertain result belongs to one disk in both traces. Only one closes the original opening with that result. Neither shows that a particular file was lost.
- 2026-12-28T01:27Z checked: Show which fields survive the missed event, including any history bound. Compare a changed attachment and a new opening on the same attachment. Distinguish exact attribution, possible impact and no evidence.
- 2026-12-28T01:29Z The opening associated with each volume immediately before close would distinguish these histories. The producer still knows it then. A partial close can leave a wider disk error interval, so the association alone would not establish which files were affected.
  - Left a repeatable paper trace and generated version 1 records. Pressure remained elevated, so no tests ran. No real media, service or transfer was used.
- 2026-12-28T01:29Z checked: Give a repeatable example of the limit or the correct match. Report the smallest missing fact, if any, and where it would be available. Never repeat a copy or claim a drive is safe.
- 2026-12-28T01:30Z I reviewed the producer at 29d347749 and independently reconstructed both final records from the generated examples. Both matched exactly. The failed eject closed the original opening in one case and a later one in the other.
  - OS confirmed the boundary. A failed eject still warrants a disk warning even when a later disappearance says no write was in progress. The next OS integration will tighten that report.
- 2026-12-28T01:30Z done

## Result

Even with the destination recorded at dispatch, Files cannot reliably link a missed closing to an individual copy. The final report identifies the disk. Seeing the opening at close distinguishes participation, but cannot prove file loss.
Both generated histories gave the same final fields. No device or running service was used.
