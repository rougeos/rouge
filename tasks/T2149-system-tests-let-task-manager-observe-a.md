---
id: T2149
title: System tests — Let Task Manager observe a generated app group through the testing package
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T17:25Z
parent: T506
---

## Goal

The running apps test in apps/task-manager/test/runningApps.test.mjs imports observeRunningApps from a private Kit source path. T2112 found that moving the implementation would break the app suite.

Expose a testing entry point in @rouge-kit/system/testing for the same reader with an explicit fixture directory and polling interval. Keep the normal runtime interface unchanged. Apps can supply the caller change.

## Done when

- [ ] A test can observe a generated app.slice with the existing reader and stop watching without needing the current session’s units or a private source import.
- [ ] Agree the entry with Apps. Run the Kit and Task Manager runningApps tests using the same reader, including restart and last reader cleanup.
