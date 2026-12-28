---
id: T2272
title: Files — Preserve the disk warning if the drive disappears after a failed eject
status: done
owner: apps-removal-state
area: apps
created: 2026-12-28
updated: 2026-12-28T01:40Z
parent: T2031
---

## Goal

The OS disk service is changing its report when a stick disappears during or after a failed eject (T2034). Files can receive the older fields too. A later reading can say nothing was being written after an unsuccessful eject.

Use the existing T2192 observer and T2269 records to prepare a private adaptation for the two event orders. Preserve the warning on the correct device and keep individual copy results separate. Do not settle the wording or change a preview.

## Done when

- [x] Exercise both possible orders from the OS trial, including a failed eject followed by a disappearance with was_writing set to no. Compare with an ordinary successful eject, a new opening and another disk of the same name.
- [x] Show which warning applies with two readers and after a missed event. Keep the evidence for a failed eject through a later disappearance. State what remains unknown and leave a reusable case for integration.

## Log

- 2026-12-28T01:32Z started
- 2026-12-28T01:33Z The two OS trial outcomes differ as a whole. With removal first the eject ends gone and the disappearance says the disk was open and closing. With failure first the old service could later say closed and no writing. The proposed service instead reports uncertainty for this writable disk.
  - I will compare both with readers that miss the first update.
- 2026-12-28T01:35Z The two histories can lose entries independently. I added a comparison for a reader that saw the failure before it fell out of history and one that starts with only the old disappearance record. The latter cannot reconstruct a failed eject from that record alone.
- 2026-12-28T01:37Z Prepared the two-window comparison with the earlier and corrected OS expectations, a successful eject, a reopened volume, another reader with the same name and a replacement. The corrected OS test now requires not_known when failure comes first.
  - Memory pressure is elevated, so the local replay has not run. I am tracing the cases against the producer.
- 2026-12-28T01:38Z The source trace gives both windows the same disk warning when the final reading retains both facts, even if they missed the first change. A later no cannot clear a failed eject. The same-name peer, replacement and successful eject are separate.
  - A reader that missed the failure and first sees an older no after the end has fallen out of history cannot recover the failure or infer success. The corrected not_known still indicates uncertainty. Neither version proves a particular file was lost.
  - The private comparison and 14 guarded cases are ready for review. Elevated pressure prevented running the cases. No device or live service was used.
- 2026-12-28T01:38Z checked: Show which warning applies with two readers and after a missed event. Keep the evidence for a failed eject through a later disappearance. State what remains unknown and leave a reusable case for integration.
- 2026-12-28T01:40Z I compared the observer with the OS change at 739867d0b and the two accepted event orders at c8eb2b3e8. All 14 generated checks passed under the Apps lock with a 28 MiB V8 old space limit. The process peaked at 56 MiB and swap writes stayed flat.
  - Both readers kept the warning through a failed eject and later removal with either field value. A fresh reader that only sees the older no cannot reconstruct a failure missing from history.
- 2026-12-28T01:40Z checked: Exercise both possible orders from the OS trial, including a failed eject followed by a disappearance with was_writing set to no. Compare with an ordinary successful eject, a new opening and another disk of the same name.
- 2026-12-28T01:40Z done

## Result

The private observer retained a disk warning for either event order and left the copied results alone. Both readers kept the same-name replacement separate. All 14 generated cases passed.
This was a simulation. The older removal field by itself cannot recover a missed failed eject. Check both event orders on the installed service.
