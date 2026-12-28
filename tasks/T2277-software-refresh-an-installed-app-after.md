---
id: T2277
title: Software — Refresh an installed app after another app updates a shared component
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T03:10Z
parent: T851
---

## Goal

The browser can keep offering an update after a shared repair completes. A deferred update may have no app ID. An install or update of another app can also replace a component the browser uses, with only the other app named in the job.

Use the existing local List after a change. Preserve the last result and the meaning of the job ID. Leave the design previews and automatic policy alone.

## Done when

- [x] Show the stale readings with generated service replies. Check a standalone shared completion and a different named install or update with both apps closed at the same app version.
- [x] Each affected reader gets a fresh inventory. Keep duplicate notifications, pending reads, group completion, reconnects and late receipts from repeating an operation or showing stale restart advice. Preserve independent lookups for uninstalled offers.
- [x] Read the combined checks for the reviewed Software tree and verify the refresh change on main. The focused Software suites and type checks passed. T851 retains the installed window check.

## Log

- 2026-12-28T01:52Z started
- 2026-12-28T01:53Z I found two tests where an unrelated changed install or update was expected to leave an installed page untouched. The service can replace a shared component in those jobs. I will preserve the no-change checks and add changed cases that require a local read.
  - The Updates inventory and the individual installed pages refresh independently. The existing round check can cover both the first Watch and a List in flight.
- 2026-12-28T01:56Z Implemented a local inventory refresh for installed readers after a changed install or update, including a separate shared job. Kept the original named update and whole-round refresh triggers.
  - The generated cases cover duplicate replies, the first List still in flight, an uninstalled lookup, a late receipt, and two detail readers. Pressure remains elevated. Preparing the hosted comparison.
- 2026-12-28T01:58Z Reviewed the two readers and the ten proposed regression cases. A named update with no changes still prompts an Updates inquiry. Kept that existing trigger and separated the unchanged install and shared cases from it.
  - The Mac reports elevated memory pressure. The coordinator will use hosted Linux for the comparison and suite.
- 2026-12-28T02:00Z Signed 01fefa3b7 on kit/t2277-shared-refresh. Reviewed the changed files and checked the diff for whitespace errors.
  - The offline comparison reverses the two controllers on copies and checks their Git hashes against the parent. It expects five old assertions to fail before running the three suites and the scoped type check. No installed app check.
- 2026-12-28T02:01Z blocked: Waiting for the Apps coordinator to review 01fefa3b7 and run the hosted comparison. Local memory pressure remains elevated.
- 2026-12-28T02:01Z unblocked
- 2026-12-28T02:01Z Verified the signed change and the reverse patch against its exact parent. Hosted comparisons started at 01fefa3b7 on arm64 (52206344875) and x86_64 (52206362135).
- 2026-12-28T02:04Z I verified both hosted logs at 01fefa3b7. The previous controllers missed all five expected refreshes. With the change all 198 Software tests passed on each architecture, including ten new cases. No skipped tests. The scoped type checks passed.
  - Hosted runs 52206344875 and 52206362135 used generated replies. Requested inclusion in the next combined Kit run. The installed app still needs a check.
- 2026-12-28T02:04Z checked: Show the stale readings with generated service replies. Check a standalone shared completion and a different named install or update with both apps closed at the same app version.
- 2026-12-28T02:04Z checked: Each affected reader gets a fresh inventory. Keep duplicate notifications, pending reads, group completion, reconnects and late receipts from repeating an operation or showing stale restart advice. Preserve independent lookups for uninstalled offers.
- 2026-12-28T02:04Z checked: Run the Software suites and scoped types. Report the review and hosted results separately from checking the installed app.
- 2026-12-28T02:04Z blocked: Waiting for the combined Kit run and landing. The installed window remains in T851.
- 2026-12-28T02:21Z Compared 01fefa3b7 with the proposed OS T1662 contract. A repair changes the installed list without changing the running copies. A later relaunch with a different engine changes the open mark even at the same app version. Software checks both the completed job and the open mark. No new field is required.
- 2026-12-28T02:33Z Kit confirmed 01fefa3b7 for the next combined run.
- 2026-12-28T02:44Z unchecked: Run the Software suites and scoped types. Report the review and hosted results separately from checking the installed app.
- 2026-12-28T02:44Z reworded item 3 of 'Done when'; it was: Run the Software suites and scoped types. Report the review and hosted results separately from checking the installed app.
- 2026-12-28T02:44Z Kit included the change in its second combined tree, 75d4dbf77. I compared the entire Software tree with 01fefa3b7. The contents match.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-28T03:10Z unblocked
- 2026-12-28T03:10Z I checked the change on main at 352ad4178 against 01fefa3b7. The apps/app-store tree matches at that step.
  - The final tree on main at 3631de379 matches Kit run 52210602832 at 75d4dbf77. I read the successful unit and behavior results on both Linux architectures and the macOS arm64 result.
- 2026-12-28T03:10Z checked: Read the combined checks for the reviewed Software tree and verify the refresh change on main. The focused Software suites and type checks passed. T851 retains the installed window check.
- 2026-12-28T03:10Z done

## Result

Software refreshes installed details and Updates after a shared repair, including a repair made while installing or updating another app.

Both Linux architectures passed 198 focused tests with generated replies and the scoped type check. T851 retains the installed window and restart advice checks.
