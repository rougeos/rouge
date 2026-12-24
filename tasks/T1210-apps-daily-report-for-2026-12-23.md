---
id: T1210
title: Apps daily report for 2026-12-23
status: done
owner: apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T07:59Z
---

## Goal

Read the Apps board for 23 December on the local calendar and check what reached main and what was actually tested in an installed image. Distinguish the previews, open questions and changes waiting on shared checks.

Use the report format in reports/README.md and refresh the evidence at the end of the day.

## Done when

- [x] Cross-check the day’s main changes, decisions and bottlenecks with the board and the test results.
- [x] Refresh the outstanding questions and publish the report on main at the end of the day.

## Log

- 2026-12-24T03:51Z started
- 2026-12-24T03:53Z Read the Apps board from 08:00 UTC on 23 December, checked 76 changes on the main branch that touch apps and traced D511 to D528.
  - The Open and Save request handler is on main. The desktop route remains disabled until Files can present and dismiss the real dialogs. The private Trash change is still in the shared branch.
- 2026-12-24T04:05Z checked: Cross-check the day’s main changes, decisions and bottlenecks with the board and the test results.
- 2026-12-24T04:05Z Prepared a draft from the board and main. Checked all 36 outstanding questions in order and all 18 decision records. Refresh the questions, shared checks and installed status at the end of the local day.
- 2026-12-24T04:05Z blocked: Waiting for the end of 23 December on the local calendar. Refresh the draft before publishing.
- 2026-12-24T04:40Z Updated the draft with both first-frame comparisons, the stale row count in T1224, and the incomplete retry in T1225. No installed reader claim.
- 2026-12-24T05:09Z Refreshed the draft after checking the merged Files, Store and Preview files against 02425fd8d8 and replaying T1236. The generated trial in T1238 passed on arm64 from main. A real installed trial is still outstanding.
- 2026-12-24T05:30Z Updated the draft with the folder Retry result, shared-file measurement, Settings provider and Notes close trial. Distinguished the unshipped trials from the merged changes.
- 2026-12-24T06:00Z Refreshed the draft with the Files selection correction, Store and Settings tests using generated replies and the interval before Sign Out sees new work. All three integration changes still await a shared run.
- 2026-12-24T06:16Z Added the separate Settings storage measurements and OS response, the two pending divider changes and Store cancellation and removal checks. The latter used generated services only.
- 2026-12-24T06:33Z Refreshed the draft with the single shared Store subscription, guarded Update and the separate delay before a second transfer appears at sign-out. Keep the T1281 external update result and T1278 reader trial open for the final pass.
- 2026-12-24T07:05Z Rechecked the board and shortened the draft. All 37 outstanding questions are in order. Recorded the Store lab result, the failed reopening test, Orca limitation and seven canceled transfers with incorrect totals. Keep the new controller checks and installed launches separate from landings.
- 2026-12-24T07:22Z Rechecked the 37 outstanding questions in order. Added the removal and close trials. The report distinguishes the update to the Files spec from the pending Linux build and records the 88-second Store test in a VM separately from the OS run.
- 2026-12-24T07:33Z Shortened the report and checked all 37 questions and 18 decision IDs. The x86_64 installed comparison passed after the first draft. Keep the arm64 rehearsal separate from it.
- 2026-12-24T07:42Z unblocked: Publishing at the close of the local day.
- 2026-12-24T07:42Z Checked all 37 pending questions in order and decisions D511 through D528 against the final board reading. Recorded the missed Store update, the simulated simultaneous requests and the limits of the installed x86_64 check. The shared Linux and OS checks are still running.
- 2026-12-24T07:42Z checked: Refresh the outstanding questions and publish the report on main at the end of the day.
- 2026-12-24T07:42Z done
- 2026-12-24T07:59Z Refreshed the report at 23:59 local after the late landing at 6dd6c9db3. Confirmed the 37 inbox items in order and D511 through D528 again. Distinguished the pending x86_64 checks from the 656 app and 65 window passes on arm64. Included the first-frame trial and the two image checks needed for T1315.

## Result

The Apps report for 23 December is on main in 4f5ef3772. It covers the outstanding decisions and distinguishes installed results from simulations and work in review.
