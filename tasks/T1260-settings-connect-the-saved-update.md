---
id: T1260
title: Settings — Connect the saved update preference to the shared app service
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T852
---

## Goal

Use the Kit T1254 Watch and SetUpdates methods in a Settings controller. Replace the generated interface in T1255 with the shared definitions. One Watch covers open Settings consumers, and none stays open after the last one closes.
Keep the real design in T372. No windows, preview changes or calls on the person’s account. This task covers the independent controller and its checks only.

## Done when

- [x] Demonstrate initial, external, unknown, unreadable and failed readings with recorded or generated replies through Kit. An acknowledged write uses the saved value. An uncertain write never repeats by itself. Old callbacks and replies must not change a newer screen.
- [x] Verify the Settings types, dependency declarations and checks, including two mounted readers and reopening. Confirm that job progress alone does not redraw the setting. Report the actual system and screen work left to T852.

## Log

- 2026-12-24T05:43Z started
- 2026-12-24T05:44Z Kit now has both typed methods. SetUpdates reports the saved value, and Watch supplies complete snapshots with a distinct missing reason. I will use one shared subscription while the Settings readers are mounted and check actual Kit calls against a private generated service.
- 2026-12-24T05:46Z The controller now reads AppJobs.updates directly. It shares a Watch, stops the stream for a write, and starts a fresh one on a reply or lost delivery. Settings strict types passed on the isolated 58dc1475c checkout. Next I’m checking real typed calls over Kit’s fake service with two mounted consumers.
- 2026-12-24T05:48Z Mounted two Settings consumers through Kit’s renderer with no window. Kit’s own socket fixture confirmed one Watch, a shared pending write, no redraw on three job-only changes, and disconnection after last close. Reopen waited for a fresh snapshot.
  - A lost or contradictory reply made one SetUpdates call and started a fresh Watch. Unreadable and unknown values stayed distinct from Off. An acknowledged value could differ from the press. The refusal and late-reply checks passed.
- 2026-12-24T05:48Z On 58dc1475c, strict Settings types, controller structure, dependency and lock consistency passed. All 41 Settings checks passed, including six new ones. Replay with bash build/t1260/replay. The uncommitted patch is ready for coordinator review.
  - T852 still needs the installed service on both architectures, one shared instance supplied by the Settings root and the approved T372 screen. No live service, user data, design or installed target was exercised.
- 2026-12-24T05:48Z checked: Demonstrate initial, external, unknown, unreadable and failed readings with recorded or generated replies through Kit. An acknowledged write uses the saved value. An uncertain write never repeats by itself. Old callbacks and replies must not change a newer screen.
- 2026-12-24T05:48Z checked: Verify the Settings types, dependency declarations and checks, including two mounted readers and reopening. Confirm that job progress alone does not redraw the setting. Report the actual system and screen work left to T852.
- 2026-12-24T05:50Z Verified 41 Settings checks, controller structure, strict types and lock consistency. Reconstructed the supplied patch in a second index and matched the signed commit tree at 018bec52e. Sent to Kit for the shared run after T1254.
  - No real changes to the computer were made. T852 still covers the screen and installed service.
- 2026-12-24T05:50Z blocked: Waiting for OS T516 and Kit T1254, then shared checks on both Linux targets and landing.
- 2026-12-24T08:52Z blocked: Landed on main in 911b4bab1. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 911b4bab1. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

Settings follows the confirmed automatic update policy, including after a missing reply. Landed in 911b4bab1.
