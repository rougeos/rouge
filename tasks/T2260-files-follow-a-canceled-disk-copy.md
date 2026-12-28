---
id: T2260
title: Files — Follow a canceled disk copy through a busy database
status: done
owner: apps-cancel-answer
area: apps
created: 2026-12-28
updated: 2026-12-28T00:54Z
parent: T2031
---

## Goal

T2255 found that retiring a copy while a writer held the database could leave an unstarted entry. Find out when an individual cancellation can be saved without ever starting that copy.

Compare an active queue, Finish and immediate shutdown. Keep the trial private and distinguish what still needs a real disk.

## Done when

- [x] Reproduce or rule out the missing cancellation with a real writer and two readers. Check the saved result on reopening and count the starts.
- [x] Test a bounded answer only if safe for an unchanged pending request. Include a changed row, repeated contention, a neighbor, Stop and Finish.
- [x] Record the narrowest safe next step and its limits for T2031.

## Log

- 2026-12-28T00:49Z started
- 2026-12-28T00:50Z Cancel removes a waiter before trying to save its answer. The current retry covers only claimed work. The existing answer update checks the session, batch, full request, state and missing result. I will compare one additional save of an individual cancellation against that same check.
- 2026-12-28T00:52Z On 48aeb8007, a busy cancellation left the live job canceled but both database readers reported unstarted, even after release and two reopens. A single guarded answer write recovered all six transient cases in the comparison.
  - Changed session, batch, request, claim and prior answer each refused the overwrite. The copy never started. Both queues had zero restored starts in 64 reopens combined.
- 2026-12-28T00:52Z checked: Reproduce or rule out the missing cancellation with a real writer and two readers. Check the saved result on reopening and count the starts.
- 2026-12-28T00:52Z checked: Test a bounded answer only if safe for an unchanged pending request. Include a changed row, repeated contention, a neighbor, Stop and Finish.
- 2026-12-28T00:52Z A repeat passed all 16 cases per version, including a real timer. Keep the request removed from waiting and retry only its unchanged cancellation answer once after a busy write. Finish can wait for that callback. Stop and immediate end retire it, and a second refusal leaves unstarted evidence.
  - The independent neighbor completed once in all 14 non-stopping cases per version. Disk closing and producers were simulated. Actual hold release and safe removal still need the native path.
- 2026-12-28T00:52Z checked: Record the narrowest safe next step and its limits for T2031.
- 2026-12-28T00:52Z Additional review identified a possible pending row with saved progress. I will compare the first draft with an extra pending-only condition and verify that claimed work still saves its result after progress.
- 2026-12-28T00:53Z unchecked: Record the narrowest safe next step and its limits for T2031.
- 2026-12-28T00:53Z The first draft erased a sample of 4 of 12 bytes injected on the pending row. Requiring null progress for pending answers preserved the sample in both readers and two reopens. A claimed peer with the same progress completed normally.
  - All 17 cases passed on both versions, plus the queue-only negative control. There were no restored starts across the 70 reopens. Keep both changes together in a future correction.
- 2026-12-28T00:53Z checked: Record the narrowest safe next step and its limits for T2031.
- 2026-12-28T00:54Z I repeated the original and revised 17 cases and the failing control. The controller alone erased the injected progress. The pending row check preserved it and the claimed copy still finished.
  - The canceled item never started. All 70 reopens started nothing. The disk handoff still needs a native check.
- 2026-12-28T00:54Z done

## Result

A single delayed cancellation write worked for an unchanged pending copy in six brief lock cases. Requiring no saved progress protected a changed row. No copy restarted in 70 reopens. The change remains a private trial.
