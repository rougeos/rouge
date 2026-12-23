---
id: T1020
title: Files — Keep live transfer speeds consistent across views
status: in-progress
owner: t1020-transfer-rates
area: apps
created: 2026-12-23
updated: 2026-12-23T20:29Z
blocked: Waiting for the joint Linux checks, review and landing. The T797 design and the native window handoff in T856 remain separate.
parent: T797
---

## Goal

Connect a nonvisual controller to the existing process queue for the collapsed summary, combined transfer window and separate transfers. The T797 preview uses examples, including an older rate calculation. Keep that preview unchanged.

Read one set of progress observations. Update on queue changes and while a displayed rate ages. Use the existing meter and combinedRate. Closing a view must never stop the job.

## Done when

- [x] Exercise the controller with simultaneous views, a transfer moving between groups, an empty file, a rename, a slow copy, a stall and a final write. A positive speed needs at least a second of samples. Each operation contributes at most once to a displayed total.
- [ ] Check subscribe, close and remount, including no idle polling after the last reader leaves. Preserve current reads across renders. Run the focused checks and verify both Linux targets before landing. Keep user-facing design and desktop windows with T797 and T856.

## Log

- 2026-12-23T20:18Z started: Reading main’s T962 meter and shared TransferQueue against the T1018 review. Leaving the T797 examples and UI untouched.
- 2026-12-23T20:20Z The queue already owns the T962 meter. Its snapshot method deliberately samples the clock on every call, so giving it directly to React would produce unstable snapshots and different readings across simultaneous views. I will share each observed result and recompute only group totals with combinedRate.
- 2026-12-23T20:24Z Initial Linux arm64 run passed 43 checks. A controlled clock with one view and eight views gave the same 36 reads across 16 producer reports and 20 clock ticks. Only those 16 reports entered the meter.
  - A transfer hidden from all views stops the clock and revealing it after the stall reports zero. Reviewing reader failures, nested dismissal and editable conflicts.
- 2026-12-23T20:26Z The four-file change is ready for review in kit/t1020-transfer-rates at base f792d8e4d. Scoped types, Kit controller structure and 45 focused checks passed on Linux arm64. Diff and logs in build/t1020.
  - The shared subscription isolates reader failures through tellReaders. A dismissal during the stall tick left the latest status for the next reader. Each view can edit its own conflict target without changing another view or the queue. A zero-byte copy had no measuring state and never hid a measured copy.
  - The rate formula, example preview and UI remain unchanged. Both-target verification is pending.
- 2026-12-23T20:26Z checked: Exercise the controller with simultaneous views, a transfer moving between groups, an empty file, a rename, a slow copy, a stall and a final write. A positive speed needs at least a second of samples. Each operation contributes at most once to a displayed total.
- 2026-12-23T20:26Z Signed local commit 7329f4630 on kit/t1020-transfer-rates, parent f792d8e4d. Verified the signature and the same approved four-file diff before and after signing. No push.
  - Waiting for the coordinator’s workflow on Linux arm64 and x86_64 and integration review. The T797 design and T856 desktop work remain separate.
- 2026-12-23T20:27Z Checked the shared clock, nested dismissal, per-view conflict state and focused log. Verified the signature and four-file diff for 7329f4630 and sent it to Kit for the two-target run.
- 2026-12-23T20:27Z blocked: Waiting for the joint Linux checks, review and landing. The T797 design and the native window handoff in T856 remain separate.
- 2026-12-23T20:29Z Verified that 49aac2eb6 and the four files in the joint branch at abc5c8ab6 match the signed transfer controller. Both Linux targets and the landing remain open.
