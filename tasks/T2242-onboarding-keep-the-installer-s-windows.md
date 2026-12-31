---
id: T2242
title: Onboarding — Keep the installer’s Windows warning with the right plan
status: done
owner: apps-setup-plan
area: apps
created: 2026-12-27
updated: 2026-12-27T23:27Z
parent: T497
---

## Goal

An installation can affect access to a Windows drive on a different disk. Check the installer screen states with the OS T2185 simulator before integrating the screens.

Use generated disks only. Compare the earlier lost Start reply and bad USB cases with an extra disk arriving before the first write. Keep the reviewed preview unchanged.

## Done when

- [x] Exercise the three warning codes and a paused drive using the branch simulator. Check an unconfirmed request, explicit confirmation for this plan, a changed plan and the fields needed when several disks are named. No real drives or recovery material.
- [x] Compare disk_changed at Start with disk_came in Watch. Check a late observer and a missing reply. Show which state supplies the final reminder on refusal, cancellation, success and failure. Check which failures allow saying nothing was written. Leave a repeatable trial and identify simulation limits.

## Log

- 2026-12-27T23:18Z started: I will compare plan warnings and final reminders in the OS screen simulator. I will check how the client reconnects after a lost Start reply and when it can report that nothing was written.
- 2026-12-27T23:19Z Probe reports every paused drive. The plan counts only disks that would remain. A matching Watch supplies the reminder after Start, including when the target itself is paused.
  - Start can also update the plan’s reminder while retaining its identifier. I will check what happens if the client compares entire plan snapshots.
- 2026-12-27T23:19Z Local memory pressure is above normal. Preparing the bounded offline cases before starting the simulator.
- 2026-12-27T23:21Z The bounded replay is ready with warning, paused-target, bad stick and changed-disk cases. The guard exited before starting any stand-in because memory pressure was still elevated. I will review the client comparisons while waiting.
- 2026-12-27T23:21Z The OS draft can update the final reminder without changing the plan identifier. Compare the identifier when rejoining Watch. Check the result for a paused drive on the target disk before and after the first write.
  - Both Apps checks are deferring local execution while memory pressure is elevated. OS reported two new worktrees and a short service test. Kit and Mac confirmed no active heavy work.
- 2026-12-27T23:22Z blocked: Waiting for normal Mac memory pressure. The simulator and client comparison are ready. The guard deferred the run before it started.
- 2026-12-27T23:22Z Two disks may have the same capacity and no model or serial number. In the proposed interface those disks can return identical notes, with no way to match a warning to one of the disks from Probe. I asked OS whether each warning could include its disk identifier.
- 2026-12-27T23:23Z OS accepted the duplicate warning case for T2185. Each warning will include Disk.id as a string in its names. The new simulator should cover both unnamed disks affected and only the second one affected. Use the current branch as the comparison before that change.
- 2026-12-27T23:23Z unblocked: Normal memory pressure returned. The guarded replay completed all 17 cases.
- 2026-12-27T23:23Z The simulator refused six unconfirmed Starts and one obsolete plan. Five confirmed plans started, including one with four warnings. Two generated disks produced identical warning fields.
  - OS plans to add the string disk ID to each warning. This trial keeps the earlier three fields at 812adfe41.
- 2026-12-27T23:23Z checked: Exercise the three warning codes and a paused drive using the branch simulator. Check an unconfirmed request, explicit confirmation for this plan, a changed plan and the fields needed when several disks are named. No real drives or recovery material.
- 2026-12-27T23:23Z Two changes detected at Start were refused. A later disk arrival failed in Watch before any write. All five dropped replies rejoined without resending Start. All 13 late readers got their matching terminal state.
  - Choosing a paused disk gave a true Probe reminder and a false plan reminder. Backing out or failing before writes kept the reminder. Success or a late failure removed it. A newly paused disk changed the plan reminder while the identifier stayed the same.
- 2026-12-27T23:23Z checked: Compare disk_changed at Start with disk_came in Watch. Check a late observer and a missing reply. Show which state supplies the final reminder on refusal, cancellation, success and failure. Check which failures allow saying nothing was written. Leave a repeatable trial and identify simulation limits.
- 2026-12-27T23:26Z I repeated the 17 cases on 812adfe41 and matched the recorded results. All five lost replies recovered by reading Watch without another Start. The paused target still needed the Windows reminder on cancellation and an untouched failure. The reminder cleared on success and after a failure following the erase.
  - A newly paused disk changed the plan’s reminder while keeping its ID. Comparing every field lost that completion. The proposed string disk ID for warnings still needs a separate check when OS makes it available.
- 2026-12-27T23:27Z done

## Result

The installer handoff landed in 57f733ead. I reproduced 17 simulations, including five lost replies. Match the plan ID and read the final reminder from Watch. OS T2185 will add disk identifiers to distinguish identical warnings. The new field and real installer screens remain untested here.
