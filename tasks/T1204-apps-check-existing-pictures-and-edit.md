---
id: T1204
title: Apps — Check existing pictures and Edit commands against the new Kit behavior
status: done
owner: Apps review agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:05Z
parent: T854
---

## Goal

Review existing apps and the open design branches against Kit’s new image delivery and menu focus behavior in T1146 and T1094.

Trace how long an earlier picture can remain visible when a request changes, ends or fails. Check which Edit commands an app handles while someone is typing.

## Done when

- [x] Identify cases that rely on the earlier image or command behavior. Cover Quick Look, Preview, Files and the other existing apps, including open previews. Distinguish changes still on a work branch.
- [x] Give a concrete path for each change needed and any request to Kit. Check the relevant controller behavior with generated inputs when possible. Do not change the visual designs.

## Log

- 2026-12-24T03:31Z started
- 2026-12-24T03:32Z started
- 2026-12-24T03:34Z Pinned Kit joint-g1 at f2de64562 and compared its delivery and focus rules with main 898870e02. The image backend handles supplied decoded pixels immediately. Same-element retention during loading applies to encoded and file sources. Checking all 18 registered Apps examples and the active work branches for those paths and field edits.
- 2026-12-24T03:40Z Locked offline Linux arm64 replay passed 13 generated Files and Preview cases, plus direct controller and registry checks. Controlled replacement and dismissal released all five decoded pictures and closed seven file handles. Field Select All took priority, with no fallback to rows on an empty field. No app declares a six-role Edit menu. Invoking undeclared roles in a synthetic menu reports unknown commands, a constraint only for future menus.
- 2026-12-24T03:43Z checked: Identify cases that rely on the earlier image or command behavior. Cover Quick Look, Preview, Files and the other existing apps, including open previews. Distinguish changes still on a work branch.
- 2026-12-24T03:43Z Source review of 18 registrations and 44 additional worktrees found no Apps workaround that relies on the old Kit behavior. The T650 comparison explicitly retains the previous name and pixels until success, failure or dismissal. T659 and joint Kit replace by item ID. If Open stays, T1189 already covers the displayed identity it needs. The T643 and T508 examples key generated page art by page or app. No registered entries changed.
- 2026-12-24T03:44Z The expanded Store, thumbnail and dismissal replay has waited 2½ minutes for the shared Linux slot. The command stops after 225 seconds, including the 40-second limit once it starts. The first controller replay and the source review are already complete.
- 2026-12-24T03:45Z Coordinator reviewed the 18 entries and replayed the earlier 13 cases on Linux arm64. The expanded 22 passed on macOS with generated data.
  - The delayed Quick Look reply after dismissal left six of six pictures released once and eight of eight files closed. Select All stayed in the focused field even when empty. Controlled inputs do not measure native focus or GPU timing.
- 2026-12-24T03:45Z The expanded Linux run timed out after 225 seconds waiting for the shared slot. No additional Linux tests started. The Apps coordinator independently replayed the expanded checks on macOS and reported 22 passed, six picture releases and eight closed handles. No new Kit request or app change is needed for these two changes.
- 2026-12-24T03:45Z checked: Give a concrete path for each change needed and any request to Kit. Check the relevant controller behavior with generated inputs when possible. Do not change the visual designs.
- 2026-12-24T03:45Z blocked: Waiting for Apps coordinator review and closure.
- 2026-12-24T03:45Z done
- 2026-12-24T03:54Z The expanded replay also passed all 22 on Linux arm64 in the shared T1205 run. The dismissed reader released six of six pictures and closed eight of eight file handles.
- 2026-12-24T04:05Z done

## Result

Reviewed all 18 registered examples and 44 additional worktrees. No current app needs a change for Kit’s picture and Edit behavior. Recorded the Quick Look handoff in T650 and the review.

The first 13 checks passed on Linux arm64. All 22 expanded checks passed on macOS with a controlled host. The expanded Linux replay expired in the queue. Native menu and graphics timing were outside this review.

Follow-up after the first Linux attempt timed out in the queue. The expanded 22 cases passed on Linux arm64 in the T1205 run. Dismissal released all six pictures and closed all eight file handles.
