---
id: T848
title: Files — Start a transfer with the items and folders the person saw
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T814
---

## Goal

Connect the live folder cache to the shared transfer queue in T814 and T846. Capture the original entry and both directory identities from the displayed listings. If they change while preparing a transfer, report that before enqueueing anything.

Keep this work independent of the transfer windows, explicit Quit and cross-volume deletion. Use generated folders only. Leave live move commands unavailable during the T834 review.

## Done when

- [x] A matching selection starts one job. A stale listing, replacement, changed parent or unavailable identity starts none. Preserve non-text names.
- [x] Measure the work for one selection in a large folder. Verify controlled cases and both native Linux targets before landing.

## Log

- 2026-12-23T14:06Z started: Reviewing T785 and T819 identity checks and preparing one Files cache handoff to the transfer queue. No live command or UI change.
- 2026-12-23T14:07Z Signed local 2c5d55b17 combines the transfer queue with 6a20e117e. Reusing folderIndex for the displayed row and the existing pinFolder and currentStamp checks from T785 and T819. The bridge accepts both displayed snapshots and an abort signal for a superseded selection. No binding will be returned to a view.
- 2026-12-23T14:09Z The cache bridge typechecks on the merged source with T834 27f080f0c. It checks the selected row against its displayed listing, reads only that item and the two parent identities, then reopens both Home-relative paths before enqueueing.
  - The native copy and move cases now start from a displayed byte-name selection. Controlled checks include delayed replies after replacement, changed parent, selection cancellation or closure.
- 2026-12-23T14:10Z The first controlled arm64 Linux pass waited 35 s for the shared slot. All 56 transfer checks and five move/cache checks passed. Same-name replacement, parent switches, stale snapshots, selection cancellation, closure, missing evidence and refused reads started no job. Both matching cases sent byte FF once despite a distinct literal escape.
  - Generated 20,000 rows on Linux-local memory. With the display index warm and two producers held, 50 admissions after five warmups took 1.34 ms median and 3.79 ms at p95. The 100-row control took 0.46 and 0.99 ms. Each admission made two identity calls for two folders and one selected name in total.
  - The 20,000-row initial list took 18.04 ms and the display order and index took 25.30 ms separately. Timing uses real cache and directory calls with a controlled Kit host, excludes data transfer and UI, and varies with machine load.
- 2026-12-23T14:12Z Added a control that retires the selected name while watches are disabled, with both sides in the same folder. The final source and tests typecheck. The Mac pass ran 78 focused checks, 31 Linux or native checks skipped. Repeating the Linux controls and the 20,000-row timing under the shared lock.
- 2026-12-23T14:13Z The final repeat reached its 120 s limit before the shared Linux slot became available. No tests started in that attempt. Keeping the first 61 passing checks and original timing separate. Trying one bounded follow-up with the same generated inputs.
- 2026-12-23T14:13Z Signed local b2ad3c10f on kit/t848-files-transfer-selection above signed merge 2c5d55b17. Only folderCache.ts and two test files changed. Trial merges with Kit 27f080f0c and main 4a40ef4fd are clean.
  - The caller must abort superseded preparation. Once the queue accepts it, the job owns the original identities. A directory timestamp and the displayed row can reject stale observations but cannot make path lookup and a later rename atomic. The T846 destination check and no-retry behavior remain in force.
- 2026-12-23T14:15Z The bounded follow-up timed out after 105 s before its Linux slot started. The first 61 controlled Linux checks passed. The additional no-watch case and final Linux repeat remain outstanding, along with real native operations on both architectures. The untracked trial and replay steps are available to Apps.
- 2026-12-23T14:15Z checked: A matching selection starts one job. A stale listing, replacement, changed parent or unavailable identity starts none. Preserve non-text names.
- 2026-12-23T14:15Z blocked: Waiting on review and Linux availability. The native copy and move cases remain unverified on both architectures.
- 2026-12-23T14:23Z Published signed b2ad3c10f for Kit’s next shared two-architecture check, including the added no-watch case. No separate run.
- 2026-12-23T14:28Z Kit accepted the branch for a joint run on both Linux targets after 1223z. T800 and T834 have their own run in progress.
- 2026-12-23T14:33Z Kit reports the selected item passed on ext4, btrfs and macOS. T834 corrected the removed destination error on ext4 in 33db2df96. Its run is 51356930423. No change to the Files interface.
- 2026-12-23T14:57Z Kit T834 reports all 86 filesystem checks passed on btrfs and ext4 on arm64 in run 51356930423 at 33db2df96. The x86_64 result is still needed before integration.
- 2026-12-23T15:03Z Independently reviewing a870cf48c against origin/main and T800. Tracing selection through retry, cancellation, progress and completion using source and existing evidence only.
- 2026-12-23T15:05Z Reviewed b2ad3c10f in a870cf48c. Both native examples enter through the displayed byte-name selection. Controlled cases cover a delayed selection change, stale listing and switched parents. The caller still has to cancel preparation on selection change. No live command is wired here.
  - The earlier controlled 20,000-row timing and Kit’s own filesystem checks do not establish the combined Files results on both Linux architectures. No new run in this review.
- 2026-12-23T15:09Z blocked: Joint Kit run 51361676102 at a870cf48c includes b2ad3c10f. Check by 16:04 UTC. Native delivery also needs the corrected T800 and T846 results.
- 2026-12-23T15:20Z In 51361676102 on a870cf48c the arm64 Files suite passed 263 with one missing-helper skip. I verified native copy and move, byte names and refusals when the displayed item, source or destination changes. The pictures job failed on two unrelated emoji picker labels. This run does not cover the later T800 or T846 changes.
- 2026-12-23T15:25Z Run 51361676102 ended at a870cf48c with two failing emoji labels on arm64. The x86_64 build was skipped. The next shared check needs 19cdaedfa, which includes T848.
- 2026-12-23T15:26Z blocked: Run 51361676102 failed a Kit picture check before x86_64. Waiting for both Linux targets with 19cdaedfa plus the T800 and T834 corrections.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
- 2026-12-23T16:30Z blocked: Kit 51375569159 passed the Apps suites on arm64. A Quick Look failure in Kit prevented x86_64. Waiting for both targets in 51380399829 at 2b074cd70 with the T102 fix. Check by 17:28 UTC.
- 2026-12-23T16:54Z blocked: On main in db7765b85. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Measure the work for one selection in a large folder. Verify controlled cases and both native Linux targets before landing.
- 2026-12-23T17:23Z done

## Result

At db7765b85 Files checks the selected item and both folders, then checks again at dispatch.

The large-folder trial took 1.34 ms at the median for one selection in 20,000 rows. Grouped transfers are separate in T930 and T932.
