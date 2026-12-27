---
id: T2149
title: System tests — Let Task Manager observe a generated app group through the testing package
status: in-progress
owner: apps-disk-queue
area: kit
created: 2026-12-27
updated: 2026-12-27T17:31Z
parent: T506
---

## Goal

The running apps test in apps/task-manager/test/runningApps.test.mjs imports observeRunningApps from a private Kit source path. T2112 found that moving the implementation would break the app suite.

Expose a testing entry point in @rouge-kit/system/testing for the same reader with an explicit fixture directory and polling interval. Keep the normal runtime interface unchanged. Apps can supply the caller change.

## Done when

- [ ] A test can observe a generated app.slice with the existing reader and stop watching without needing the current session’s units or a private source import.
- [ ] Agree the entry with Apps. Run the Kit and Task Manager runningApps tests using the same reader, including restart and last reader cleanup.

## Log

- 2026-12-27T17:28Z assigned: apps-disk-queue
- 2026-12-27T17:28Z Kit requests named options for the folder and interval on the testing entry, the Task Manager import in the same change and a line for app authors. Apps will supply kit/t2149-running-apps for review.
- 2026-12-27T17:30Z started
- 2026-12-27T17:31Z The reader already accepts a folder and delay, and the system package has a testing entry. Its regular defaults point to the live session. I’ll require both options before starting a test reader, including from JavaScript.
- 2026-12-27T17:31Z Added observeRunningApps(onValue, onNoService, { folder, interval }) in @rouge-kit/system/testing and documented the millisecond delay. Kit and Task Manager now use that entry for generated groups. The runtime reader and package root are unchanged.
