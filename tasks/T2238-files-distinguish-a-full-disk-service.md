---
id: T2238
title: Files — Distinguish a full disk service queue from a busy drive
status: done
owner: apps-disk-busy
area: apps
created: 2026-12-27
updated: 2026-12-27T22:58Z
parent: T2031
---

## Goal

Two windows and the chooser can share the disk service’s allowance of eight requests. Show what happens when the next Open or Eject cannot start while an earlier request still owns a slot.

Compare a limit refusal to an eject that leaves a particular volume busy. Inspect which state can guide a person to retry safely after the list changes.

## Done when

- [x] Reproduce both busy replies with generated service readings and the current proposed interface. Check an expired queued Open, a lost reply after closing starts and a replacement at the same name before an explicit retry.
- [x] Count requests and effects across the two windows and a chooser. Show the smallest example of any confused result, leave a reproducible comparison and name the real service checks still needed. Keep the design open.

## Log

- 2026-12-27T22:51Z started
- 2026-12-27T22:51Z The proposal counts accepted work separately from connections. With eight open connections a ninth may close without a reply. If a caller left but its order still occupies a place, a new connection can receive Unavailable(busy).
  - I will exercise both and compare with the numbered NotEjected(busy) result. Only the last points to held volumes.
- 2026-12-27T22:52Z I checked the OS draft at ca840da7e. The connection allowance and the outstanding requests are counted separately. A connection can close without an answer before it reaches the disk service.
  - The interface treats silence like NotKnown. Only an explicit Unavailable with reason busy says the request did not start. Only a numbered NotEjected with reason busy identifies volumes still held.
- 2026-12-27T22:53Z The first replay passed 14 generated schedules. A ninth call could receive no reply, a limit refusal, or a place if an order had ended. An expired Open received NotKnown whether it had started or was still queued. Only the started one could open the volume.
  - Two overlapping eject requests can share a single event. The held volume stayed open and the other closed even though one reply was lost.
- 2026-12-27T22:54Z A mixed case sent nine requests, three per client. Eight were admitted and exactly one simulated eject closed a volume. Three identical Eject messages produced a lost reply, a numbered busy result and a limit refusal.
  - A retry by name redirected both Open and Eject to the replacement. Current attachment checks rejected stale actions in all three clients. Fresh choices dispatched once each.
- 2026-12-27T22:55Z The released-place comparison now drains and asserts all eight expired orders before recording the ninth effect. Changed openings, a mismatched eject number and a restart without retained results also prevented the old notice or retry.
  - These are generated schedules. They do not establish service timing or priority.
- 2026-12-27T22:55Z checked: Reproduce both busy replies with generated service readings and the current proposed interface. Check an expired queued Open, a lost reply after closing starts and a replacement at the same name before an explicit retry.
- 2026-12-27T22:55Z All 15 generated comparisons passed. The private replay, source references, counts, retry proposal and remaining service checks are ready for review. No installed service or design verification ran.
- 2026-12-27T22:55Z checked: Count requests and effects across the two windows and a chooser. Show the smallest example of any confused result, leave a reproducible comparison and name the real service checks still needed. Keep the design open.
- 2026-12-27T22:56Z I reran all 15 comparisons and matched the saved counts. The released-place case now drains every earlier expired order before allowing the ninth effect.
  - The mixed schedule gave eight admissions and one shared simulated eject. Timing, scheduling and real device effects still need the service.
- 2026-12-27T22:58Z done

## Result

All 15 generated comparisons passed. A silent close, a full queue and an eject with a held volume need different handling. Checking the attachment stopped retries from reaching a replacement disk.
The findings landed in 1ef413b51. Real timing and disk effects still need T2034 and T2035.
