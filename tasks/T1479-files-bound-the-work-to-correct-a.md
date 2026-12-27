---
id: T1479
title: Files — Bound the work to correct a changed size during a full reading
status: done
owner: Files listing agent
area: apps
created: 2026-12-24
updated: 2026-12-26T17:04Z
parent: T1133
---

## Goal

T1403 showed that an edit can arrive after the first group finishes. Find a way for two Files readers to share the full reading without restarting a large directory on every edit. Keep visible rows responsive. This is a private data trial ahead of the List design.

## Done when

- [x] Use generated files directly under one private test folder and the existing directory cache and watch. Compare one edit, a burst to earlier groups and a steady writer against a fresh reading. Measure duplicate calls, time to the visible rows and time until both readers agree after the writer stops.
- [x] Check interruption and departure. Bound repeated work and identify any event the existing interface cannot express. Leave UI, design, persistence and production APIs alone. Keep reproducible evidence and a concrete recommendation for the caller or Kit.

## Log

- 2026-12-24T13:40Z started
- 2026-12-24T13:42Z The T1403 public listing can stay identical after an edit to a completed group. T1466 confirmed that readers still attached receive the update. I will test a shared pass in groups of 24 with a small set of changed names and a fixed limit on repeat requests.
  - The comparison will use the existing watcher, a private observation of invalidation and an independent read of the same flat directory. No full sort or preview is involved.
- 2026-12-26T11:57Z The interrupted 12,000-file pilot completed both controls. The first single edit left one stale size in both readers. All 32 notifications concerned other names, so the caller repeated no requests. The assertion stopped the pilot before the burst and steady cases.
  - Saved the scripts and original output. The watcher timing still needs investigation before drawing conclusions.
- 2026-12-26T11:57Z blocked: Paused for the requested Onboarding review after a failed single-edit comparison. Burst, steady writer and interruption trials remain.
- 2026-12-26T16:53Z unblocked
- 2026-12-26T16:53Z Resuming the private comparison after the Onboarding review. Check the missed single edit against the current watcher and preserve the first failed run before changing the trial.
- 2026-12-26T16:54Z started: Resuming the preserved single-edit comparison against current Files. The original failed run stays intact. Replays, generated files and measurements will use separate scratch space.
- 2026-12-26T16:55Z All seven original trial checksums match. The only watcher now remains attached when the directory stamp is unchanged. The interrupted build reopened it after each refresh.
  - The first current replay caught 2,192 delayed fixture rename events in the idle case, despite the pilot’s 450 ms setup sleep. After those cleared, the public-only control missed one edited size. A private name tap corrected both single edits and the eight-file burst. Measuring watcher lifetimes and the last notification before interpreting the old miss.
- 2026-12-26T16:57Z The longer trace saw the target edit on both the old and current watcher after setup drained. T1648 fixed a real close and reattach gap. The old log lacks event timestamps, so the cause of that particular miss remains open.
  - Keeping the private caller listening while its result is in use to measure an edit at the last lookup. It can withdraw both results if notice arrives after publication. The direct file check is independent of the caller.
- 2026-12-26T16:58Z The first 12,000-row comparison finished all 14 cases. One edit, 64 writes to eight names and 16 paced writes to one name needed 1, 8 and 1 extra requests. Actual repeat lookups numbered 46, 80 and 156 including the 24 visible rows and cache retries. The two full readers matched size and modification time on every final row.
  - An edit at the last lookup produced a stale first result before a real notification arrived. Keeping the private listener until the readers left let both readers withdraw it and agree 72 ms after that edit. The public listing alone never withdrew it.
- 2026-12-26T17:00Z In three current runs each, the private caller repeated 1, 8 and 1 requests for the single, burst and steady cases. Median times to the 24 visible rows were 1.0, 13.7 and 1.2 ms. Both readers agreed with fresh readings at 194, 189 and 142 ms after the last write. Public-only controls left 1, 8 and 1 stale rows.
  - In two runs each, the last departure stopped new lookups, one departure let the other finish, and unknown name, lost watch, 25th dirty name, repeat-request limit and time limit all stopped without a result. Every measured case closed its handles, detail observers and watchers.
- 2026-12-26T17:00Z checked: Use generated files directly under one private test folder and the existing directory cache and watch. Compare one edit, a burst to earlier groups and a steady writer against a fresh reading. Measure duplicate calls, time to the visible rows and time until both readers agree after the writer stops.
- 2026-12-26T17:01Z Replay with bash build/t1479-resume/replay trial idle public single tail. The README, complete replay, traces and checksums sit beside it. All original pilot files still match interrupted.sha256.
  - Recommend a change notice scoped to the current Files listing. Keep the exact name when known, report an ambiguous event or lost watch explicitly, and listen through the lifetime of either reader. Only the Files cache sees that signal today. The request bound does not limit existing refreshes, which enumerated the directory 9 to 10 times in the steady case. No Kit or production change in this trial.
- 2026-12-26T17:01Z checked: Check interruption and departure. Bound repeated work and identify any event the existing interface cannot express. Leave UI, design, persistence and production APIs alone. Keep reproducible evidence and a concrete recommendation for the caller or Kit.
- 2026-12-26T17:04Z Repeated all 16 cases on 51b1cafe4 with 12,000 generated files. The public reading missed 1, 8 and 1 changes. The private listener caught up in 157, 200 and 111 ms with 1, 8 and 1 requested repairs. The steady writer still prompted nine directory enumerations.
  - An edit during the final lookup briefly left both readers stale. Keeping the listener until the last departure corrected them in 86 ms. The original missed event remains unexplained. These measurements are from macOS arm64.
- 2026-12-26T17:04Z done

## Result

Both readers converged with bounded corrections in the private trial. Adopt a listing-specific change listener in Files and withdraw the old result on a late edit. Stop on ambiguity or lost coverage.
