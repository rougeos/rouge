---
id: T2135
title: Files — Keep a held item alive through the copy queue
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T16:59Z
parent: T2031
---

## Goal

In T2132 the Files queue could only copy proof bytes. Stage a small private change to exercise a genuine live item through the real queue and a simulated producer. Keep the ordinary Home path working.

Use generated selections and the Kit interface. No real disk, writes to personal data or UI changes. Leave the installed handoff and Save to their own checks.

## Done when

- [x] Show when each item is released for a completed transfer, a waiting request, a conflict with a delayed answer, a refusal and a closing disk. Keep an active call intact until it finishes.
- [x] Leave a reviewable draft and repeatable focused checks, including ordinary Home transfers. Separate what still needs the volume interface, native files and decisions.

## Log

- 2026-12-27T16:51Z started
- 2026-12-27T16:52Z The queue can start work before admission returns, while a surrounding transaction can still roll back a batch. I will test both cases, including a disk closing inside the claim callback.
  - The draft keeps ordinary Home proofs on their existing path and gives held copies their own lifetime, through any conflict and retry.
- 2026-12-27T16:55Z The private queue draft now retains one source hold per selected item and shares the chosen destination until the last sibling ends. The generated checks include a pending slot, busy disk, delayed Keep Both, changed source and rollback.
  - The pressure guard deferred the first local check. I am reviewing the release paths before trying again.
- 2026-12-27T16:56Z At normal pressure all 41 unchanged queue checks passed. Four source holds fell to three on cancel, two on closing, then one and zero as each outstanding call answered. The shared target stayed until the last response. Work on another opening completed.
  - The first replay made 15 simulated calls. Keep Both and Retry reused the original object. An old confirmation and a changed occupant were blocked. Rollback and a closing disk during claim started no copies.
- 2026-12-27T16:56Z checked: Show when each item is released for a completed transfer, a waiting request, a conflict with a delayed answer, a refusal and a closing disk. Keep an active call intact until it finishes.
- 2026-12-27T16:56Z A disk closing in the Keep Both commit stopped the second copy but left the new attempt pending in history in the draft. The earlier attempt had already been released. I changed the handoff to answer the committed attempt as canceled and added that exact timing to the replay.
- 2026-12-27T16:58Z The replay now passes the Keep Both commit race. Closing before the outer commit also released an idle selection with both slots busy. A slow cleanup failure left the committed result intact and let other releases finish.
  - All 41 Home queue checks passed with 20 simulated disk calls and zero remaining holds. The patch passed its application check. Installed access, real media, selection size and retry lifetime remain separate.
- 2026-12-27T16:58Z checked: Leave a reviewable draft and repeatable focused checks, including ordinary Home transfers. Separate what still needs the volume interface, native files and decisions.
- 2026-12-27T16:59Z Coordinator review confirmed the patch applies. I replayed the unchanged Home checks and the generated disk cases. The final traces matched, including closing during Keep Both and delayed cleanup.
  - A real producer must check the two original openings and the destination’s write access after each wait. The volume owner releases remaining handles after all calls finish.
- 2026-12-27T16:59Z done

## Result

In the queue trial each idle source was released as the disk closed. Active copies finished, with the shared destination held through the last reply. No automatic retry used a changed item.

The draft uses Kit objects over simulated operations. T2031 retains the selection, volume and installed checks. No shipping change.
