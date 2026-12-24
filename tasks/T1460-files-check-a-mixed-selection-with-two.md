---
id: T1460
title: Files — Check a mixed selection with two viewer defaults
status: done
owner: Files Open agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:18Z
parent: T644
---

## Goal

T1458 established delivery to one viewer. Follow the same Files request when the first and third documents belong to one viewer and the middle document to another. Keep the defaults and documents private to the trial.

## Done when

- [x] Compare one Files submission and the individual answers with the exact generated paths each test viewer receives. Check relative order within a group and prevent duplicates. Preserve existing file type rules.
- [x] Use existing installed interfaces in a bounded isolated TEST guest only if supported. No visible windows, real preferences, real viewers, network or changes to permissions. Keep an offline replay.

## Log

- 2026-12-24T13:07Z started
- 2026-12-24T13:07Z I will use text/plain for the first and third files and image/png for the second. The generated entries will advertise both types, so only the saved choice determines which app gets each file. I will check relative order within each handler independently of which starts first.
- 2026-12-24T13:09Z The single private boot returned delivered in order A, B, A. The B handler received only the middle path. A received the first and third paths in order. Both compared exact contents, each ran once, and no extra receipt appeared.
  - The private preference returned byte for byte and both final readers found seeded A. The broader account metadata comparison failed after this. Its aggregate records a difference but omits the path and field. I am isolating that boundary offline. No further boot.
- 2026-12-24T13:09Z checked: Compare one Files submission and the individual answers with the exact generated paths each test viewer receives. Check relative order within a group and prevent duplicates. Preserve existing file type rules.
- 2026-12-24T13:09Z The guest returned accountUnchanged false. A visible mimeapps.list would have stopped the scan before assigning that field. Neither account scan found one. Both saves reported no other default changed.
  - A replay of the exact guard reproduced false with a directory timestamp change alone or an unrelated added entry. The original check retained no per-entry delta, so the path and cause remain unknown. The broader test remains failed.
  - Offline evidence and guard controls are in build/t1460. The guest stopped after 27.87 seconds, status stopped with no PID. No second boot.
- 2026-12-24T13:09Z checked: Use existing installed interfaces in a bounded isolated TEST guest only if supported. No visible windows, real preferences, real viewers, network or changes to permissions. Keep an offline replay.
- 2026-12-24T13:10Z Partial result. Delivery and private preference restoration passed. The wider account metadata check failed. Its original result, strict expected failure and guard controls remain in build/t1460. No repeat is planned.
- 2026-12-24T13:10Z blocked: The chosen viewers received all three documents in order. The private preference was restored. A wider account metadata comparison failed without retaining the changed field. Keeping the result open for T1464.
- 2026-12-24T13:18Z Independent T1464 reproduced a difference before a viewer was selected, during background setup alone. All 14 observations after that point stayed unchanged. The original run did not record a category and its broader comparison remains failed.
- 2026-12-24T13:18Z unblocked
- 2026-12-24T13:18Z done

## Result

Partial result. The selected handlers received the right three documents once in order within each group and the private preference returned to the same bytes. The wider account check failed. T1464 explains a separate startup change but cannot identify this run’s changed field.
