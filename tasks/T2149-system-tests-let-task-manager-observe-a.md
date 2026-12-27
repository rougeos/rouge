---
id: T2149
title: System tests — Let Task Manager observe a generated app group through the testing package
status: in-progress
owner: apps-disk-queue
area: kit
created: 2026-12-27
updated: 2026-12-27T18:41Z
parent: T506
---

## Goal

The running apps test in apps/task-manager/test/runningApps.test.mjs imports observeRunningApps from a private Kit source path. T2112 found that moving the implementation would break the app suite.

Expose a testing entry point in @rouge-kit/system/testing for the same reader with an explicit fixture directory and polling interval. Keep the normal runtime interface unchanged. Apps can supply the caller change.

## Done when

- [x] A test can observe a generated app.slice with the existing reader and stop watching without needing the current session’s units or a private source import.
- [x] Agree the entry with Apps. Run the Kit and Task Manager runningApps tests using the same reader, including restart and last reader cleanup.

## Log

- 2026-12-27T17:28Z assigned: apps-disk-queue
- 2026-12-27T17:28Z Kit requests named options for the folder and interval on the testing entry, the Task Manager import in the same change and a line for app authors. Apps will supply kit/t2149-running-apps for review.
- 2026-12-27T17:30Z started
- 2026-12-27T17:31Z The reader already accepts a folder and delay, and the system package has a testing entry. Its regular defaults point to the live session. I’ll require both options before starting a test reader, including from JavaScript.
- 2026-12-27T17:31Z Added observeRunningApps(onValue, onNoService, { folder, interval }) in @rouge-kit/system/testing and documented the millisecond delay. Kit and Task Manager now use that entry for generated groups. The runtime reader and package root are unchanged.
- 2026-12-27T17:32Z Verified both suites used the worktree’s system sources, including the reader inside Task Manager’s bundle. Scoped types passed for System, useRunningApps and required options.
  - Kit passed nine tests including stop and restart. The two Linux checks for open files and live units skipped on macOS.
  - Task Manager passed its generated test including same-ID restart, last reader cleanup and return to unknown.
- 2026-12-27T17:32Z checked: A test can observe a generated app.slice with the existing reader and stop watching without needing the current session’s units or a private source import.
- 2026-12-27T17:32Z checked: Agree the entry with Apps. Run the Kit and Task Manager runningApps tests using the same reader, including restart and last reader cleanup.
- 2026-12-27T17:32Z Ready for coordinator review on kit/t2149-running-apps. The diff check passed. No runtime or app source change.
- 2026-12-27T17:33Z I reviewed the four files and repeated both suites with the branch’s reader. Scoped types passed. Kit passed nine checks and Task Manager passed its check. Open file and live unit checks require Linux.
  - Signed 484886e70 is on kit/t2149-running-apps for Kit to review and include in joint 44. No separate workflow.
- 2026-12-27T17:34Z Kit accepted 484886e70 for the forty-fourth build. The shared run and Linux results are pending.
- 2026-12-27T18:04Z Kit took this in the 43 rerun. I compared 7a5766830 with 484886e70. The Kit testing export and both suites match. The changes page includes other entries too.
- 2026-12-27T18:41Z On main with 993d12960 (the framework's forty-third version). The whole run 52149312574 was read job by job on both processor types and macOS. Apps' coordinator verifies and closes.
