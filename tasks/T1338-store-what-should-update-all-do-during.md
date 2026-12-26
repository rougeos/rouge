---
id: T1338
title: Store — What should Update All do during an automatic update?
status: done
owner: apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T16:05Z
parent: T508
---

## Goal

The system can keep an automatic update in the background or, after an explicit request, treat it as the person’s job. Asking again adopts the existing work. It does not download a second copy. T1332 exercised both paths with generated replies.

## Choice

When apps are already updating automatically, should the Store just show progress, or offer an Update Now button?

I suggest showing progress. Update Now would give the existing job priority as a manual request and let the person cancel the group. It would not start a second download.

1. Show progress while the automatic update runs.
2. Offer Update Now to take over the existing update.

## Answer

- 2026-12-26T11:48Z wrote: Auto updating will follow some rules to only trigger when the user is either not using the machine, or not using the apps being updated. Update now is needed to let the user update anyway, with a confirmation dialog in case some apps will need to be closed.

## Done when

- [x] Record how to present a running automatic update and whether the person may explicitly take it over. Apply the answer to the Store action and the next design review.

## Log

- 2026-12-24T08:20Z started
- 2026-12-24T08:20Z asked: When apps are already updating automatically, should the Store just show progress, or offer an Update Now button? I suggest showing progress. Update Now would give the existing job priority as a manual request and let the person cancel the group. It would not start a second download. (1: Show progress while the automatic update runs.; 2: Offer Update Now to take over the existing update.)
- 2026-12-26T11:48Z answered: Auto updating will follow some rules to only trigger when the user is either not using the machine, or not using the apps being updated. Update now is needed to let the user update anyway, with a confirmation dialog in case some apps will need to be closed.
- 2026-12-26T12:34Z D540 requires Update Now while automatic updates would wait. Identify and confirm any apps that must close. Staging a version for the next start need not interrupt anyone. Asked OS how to handle a job already running.
- 2026-12-26T12:43Z OS confirmed a manual request retains the automatic job ID and makes it personal. The current service stages updates beside running copies. Use the restart field after staging. No closing prompt is needed for that operation. OS is taking the idle scheduling rule separately.
- 2026-12-26T12:45Z Reviewing the existing Store action and Kit receipts for a deliberate Update Now on the displayed automatic group. I will use generated jobs only, including a replacement and a lost receipt.
- 2026-12-26T12:47Z The public UpdateAll call takes no job ID. OS can adopt the existing group or, if it has ended or been cancelled during delivery, start or join a different one. Store can recheck the exact group at the press and compare the returned ID before offering Cancel. It cannot promise conditional delivery. Six mounted controls reproduced the missing action on e9c5898f6.
- 2026-12-26T12:50Z Implemented the Store action on local branch kit/t1338-update-now at d2f2349e0. Update Now sends one explicit request for the group. Only the matching receipt and a current personal group permit Cancel. A lost or changed receipt grants no ownership.
  - A delayed check could leave Update All blocked after a replacement finished. The new reading now retires that stale check. All 144 generated Store checks passed, as did strict types and controller structure. No live service or app closures. Design review remains open.
- 2026-12-26T12:56Z Reviewed d2f2349e0. The receipt and the personal group must agree for Cancel. A different group cannot take over this action. The Store controller is in the combined trial with T1637 at 63f088773. The window and installed service remain separate checks.
- 2026-12-26T13:05Z The hosted arm64 trial at 63f088773 passed all 144 Store tests, including the eight Update Now cases. The x86_64 trial at ab7de7994 has the same Store sources.
- 2026-12-26T13:16Z Hosted x86_64 run 51951814328 passed on ab7de7994. All 144 Store checks passed, including the eight Update Now cases.
  - Full Kit run 51952901489 started on the same commit for arm64 and x86_64. Check by 13:55 UTC.
- 2026-12-26T13:36Z T508 iteration 3 compares the staged Waveform update with an example that needs to close Paperplane. Cancel is the default. The current OS stages beside running copies, so that example is for a future case. The 144 Store tests passed in the arm64 unit job of 51952901489. The existing automatic group and real service still need a joint trial.
- 2026-12-26T13:59Z Landed the Store controller in c2ec25a2f. All 144 Store cases passed on each architecture in 51952901489, including eight Update Now cases. The controller checks the current group and only exposes cancellation for a matching manual request.
  - T508 still needs a design showing the running automatic group itself. Testing against the live updater remains open.
- 2026-12-26T15:30Z T1708 is preparing the real Store request in a disposable test account. OS T1642 covers when an automatic update may start. The current trial leaves that policy alone.
- 2026-12-26T15:35Z T1708 verified adoption in place with the installed arm64 service. Both readers followed one group and a stale Cancel could not cancel a later one. No setting changed. The active automatic group still needs its own example in the T508 design review.
- 2026-12-26T15:53Z Preparing a separate generated Store design for the same automatic group before and after Update Now. The current Paperplane example remains separate. No service or setting changes.
- 2026-12-26T15:54Z Extending the T508 design with a separate example of an automatic group in progress. The existing closure and staged examples remain. Show Update Now taking over the group with the same progress and withhold Cancel until the change is confirmed.
- 2026-12-26T15:57Z Prepared Apps/Store/Automatic update on the private kit/t1338-group-preview worktree. Tally starts at 42% downloaded. Update Now leaves the same download running. The group offers Cancel only after a simulated matching receipt and a personal update. Its app page has no second Cancel.
  - Waveform is already staged. The sample gives Tally a restart indication after installation to illustrate the next-launch state. The real T1708 test app needed no restart. The previous Updates entry keeps its separate Paperplane confirmation. No live service, build, launch or visual verification.
- 2026-12-26T16:05Z T508 iteration 4 adds the Automatic update example. Tally is already downloading when Update Now is pressed. The same progress continues and Cancel appears after the handover. The separate Updates example asks before closing Paperplane.
  - I checked the simulated handover at regular and narrow widths. The Store design still awaits review.
- 2026-12-26T16:05Z checked: Record how to present a running automatic update and whether the person may explicitly take it over. Apply the answer to the Store action and the next design review.
- 2026-12-26T16:05Z done

## Result

Update Now landed in c2ec25a2f under D540. The arm64 service trial in T1708 took over the existing update. T508 iteration 4 shows the action and keeps the separate example for apps that may need to close. The Store design remains in review.
