---
id: T1279
title: Store — Read the actual automatic update setting on the Updates page
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T851
---

## Goal

The current T508 preview assumes automatic updates are on. Settings T852 can turn them off and T516 may report the setting is unreadable. The Store reader in T1261 ignores any change that leaves the jobs alone.

Supply the confirmed setting for the Updates page from the same Store Watch that provides jobs. Settings remains the writer. Keep this to the controller and generated tests. Leave the preview and registered design unchanged.

## Done when

- [x] Mount two Store readers with the action owner. A settings-only change must reach them even if the list of jobs stays the same. Use a single Store subscription. Exercise on, off, missing and unknown, a heartbeat, and disconnect and reconnect.
- [x] Keep all action and cancellation guards on the current job list. No setting change should issue a request to install, update, remove or cancel, use the network or change Settings. Record the meaning of unavailable automatic updates for T508.

## Log

- 2026-12-24T06:24Z started
- 2026-12-24T06:26Z The T1261 reader drops the setting before comparing replies. Kit’s existing AppJobs contains both the jobs and the setting. I’ll keep that full reading so all readers and the action owner can check the same current object. T508 and the Settings writer remain untouched.
- 2026-12-24T06:27Z Replaying the original controller on the two new cases passed the earlier 84 checks and failed both additions. Turning updates off left the readers on their original answers, and the previous Install press could still reach the generated recipient before a render.
  - The revised shared AppJobs snapshot passed all 86 cases. Both readers saw the setting-only change. A repeated reply caused no render and the two readers and action owner still shared one continuous Watch.
- 2026-12-24T06:27Z checked: Mount two Store readers with the action owner. A settings-only change must reach them even if the list of jobs stays the same. Use a single Store subscription. Exercise on, off, missing and unknown, a heartbeat, and disconnect and reconnect.
- 2026-12-24T06:28Z For T508 only an explicit on or off confirms the setting. An unreadable saved setting pauses automatic updates until reset in Settings. Other missing or unfamiliar values leave it unknown. A disconnect withdraws the current jobs, settings and actions.
  - Both readers observed only the local List, Watch and Access until disconnect. One replacement Watch supplied fresh data. Stale Install, Update, Remove and Cancel presses were refused. A settings change left a lost-reply check intact. Verified the four-file diff, removed Kit T1254 from the worktree and repeated the two expected baseline failures and 86 passes.
- 2026-12-24T06:28Z checked: Keep all action and cancellation guards on the current job list. No setting change should issue a request to install, update, remove or cancel, use the network or change Settings. Record the meaning of unavailable automatic updates for T508.
- 2026-12-24T06:28Z blocked: Awaiting Apps review and combined Kit verification. The T508 preview and Settings writer are unchanged.
- 2026-12-24T06:29Z Signed c885f9962 for the shared build. In a separate generated socket replay, two readers followed on, off, unreadable, unknown and back to on during one Update. All 86 checks passed. The two readers shared one live request and never repeated the Update after its lost answer.
- 2026-12-24T06:29Z blocked: Waiting for the joint Kit build with T1254 and T516 and the landing on main.
- 2026-12-24T08:52Z blocked: Landed on main in 6ae925182. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 6ae925182. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

The Store reads automatic updates and job changes in one subscription. Landed in 6ae925182.
