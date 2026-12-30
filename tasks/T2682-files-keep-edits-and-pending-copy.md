---
id: T2682
title: Files — Keep edits and pending copy results protected until they finish
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T02:15Z
blocked: Waiting for Kit T2681 and an installed image on both architectures. Keep Files excluded until the desktop and Files agree it is idle, including a launch or a file dialog requested as it exits.
parent: T518
---

## Goal

If memory is short the system may ask a windowless app to exit. Files has to be able to say no while any requested change is still in flight (T2680).

Cover ordinary Home edits as well as the copy and move queue. Closing a window must never discard a write. Keep the existing Quit choices working.

Coordinate with Kit on the request to exit only when idle. Keep Files out of automatic shutdown until the installed checks pass.

## Done when

- [x] Report Rename and New Folder before submitting a write. Keep the report across window closure until the operation settles.
- [x] Keep one accurate report for overlapping operations, including the last pending transfer result. Test a busy database with and without Finish.
- [ ] With Kit and OS, verify that the installed app refuses to exit during work and accepts a safe exit when idle. Check an overlapping launch on both architectures.

## Log

- 2026-12-30T01:27Z OS and Kit agreed the desktop will ask a windowless app to exit only while idle (T2681). No answer leaves it running. A new launch must reach a process that accepts it. Check file dialogs as well as ordinary launches.
- 2026-12-30T01:28Z started: Start with the existing Kit call that registers work for the whole app. Its return value is available now. Coordinate the installed safe exit test after T2681.
- 2026-12-30T01:30Z The Files session already owns one queue for all browser windows. Use that queue for the whole work report so a completed transfer cannot clear an edit in another window.
  - When only edits or a pending result save remain, an explicit Quit can finish those writes without asking a transfer question. Keep the existing choices while a transfer is running.
- 2026-12-30T01:31Z The shared queue now covers a confirmed browser edit through its selection update, and New Folder in Save. Pending transfer results remain counted through the bounded retry with or without Finish.
  - Adding regression cases for overlapping operations, closed windows, refusal before submission and the final result save.
- 2026-12-30T01:34Z Prepared the Files implementation and focused tests on kit/t2682-files-writes for coordinator review.
  - Covered declined or failed work registration, Rename and New Folder after Close, overlapping edits and transfers, Finish, Stop, Cancel and the delayed copy result with or without Quit.
  - The diff has no whitespace errors. Checked the German and Korean work messages against the source and their message IDs. Test execution and installed verification remain with the coordinator.
- 2026-12-30T01:35Z Checked that each installed browser passes its shared cache to FilesWindows.open. Read the code and tests for refused admission, closing during Rename and New Folder, overlapping edits and transfers, and busy result retries.
  - The Files type check passed. Seven local test files ran in 15.6 seconds, 291 passed and 48 skipped. All eight new cases passed. Both Linux architectures remain to check.
- 2026-12-30T01:36Z Pushed signed b86a94d6e6 to kit/t2682-files-writes. Run 52655857439 started at 01:36 UTC with the planning job running. Check both architectures and all four app jobs.
- 2026-12-30T01:36Z blocked: Waiting for branch run 52655857439. Installed safe exit still depends on T2681.
- 2026-12-30T01:38Z The workflow chose the short path for changes confined to apps. Four jobs are running, unit and screen checks on arm64 and x86_64.
- 2026-12-30T01:45Z unblocked: Read all four jobs of 52655857439. Both architectures passed all eight new cases, types and translations. Each passed 332 component checks, two conformance checks and 101 canvas entries on clean installation. There were no unjudged screen results.
- 2026-12-30T01:46Z Signed merge de354d3bd0 is on main. Compared the merged Files tree with the branch. They match. This changes local work registration. It does not enable automatic shutdown or replace the separate installed test.
- 2026-12-30T01:46Z checked: Report Rename and New Folder before submitting a write. Keep the report across window closure until the operation settles.
- 2026-12-30T01:46Z checked: Keep one accurate report for overlapping operations, including the last pending transfer result. Test a busy database with and without Finish.
- 2026-12-30T01:46Z blocked: Waiting for the full check of main at de354d3bd0, then Kit T2681 and an installed image on both architectures. Keep Files excluded until the desktop and Files can agree it is idle and serve a simultaneous launch.
- 2026-12-30T01:48Z The full main run 52657176420 is active on de354d3bd0. An attached watcher will report the result through the Apps inbox. The folder tool retained the merged worktree while the task is open.
  - The Mac warned of memory pressure at 01:47 UTC and board reads took up to seven seconds. The lead returned the shared build limit to one slot. No Apps guest or local build was running.
- 2026-12-30T02:14Z unblocked: Main run 52657176420 at de354d3bd0 passed. I checked the job results and both Linux unit, conformance and Files behavior logs.
- 2026-12-30T02:14Z The full run had 39 successful jobs and 11 skipped. Each architecture passed all eight new regressions and 107 Files Home checks in the 588-check behavior group. Each conformance log listed one known scrolling difference in T098, with no failures or unjudged results in the groups reviewed.
- 2026-12-30T02:15Z blocked: Waiting for Kit T2681 and an installed image on both architectures. Keep Files excluded until the desktop and Files agree it is idle, including a launch or a file dialog requested as it exits.
