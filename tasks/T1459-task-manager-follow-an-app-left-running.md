---
id: T1459
title: Task Manager — Follow an app left running after Remove App Only
status: in-progress
owner: Task Manager agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:02Z
parent: T506
---

## Goal

T1456 found the app still running after Files removed its installed entry. Check whether it stays visible to the person in the session’s ordinary activity readings until its last process exits.

## Done when

- [ ] Compare the real Task Manager reader and service with the generated app’s liveness and installed state before removal, after removal and after a normal exit. Record the time to any change and whether the app can still be identified.
- [ ] Use a single bounded disposable arm64 test guest, only a generated app and the existing Keep route. No forced quit or erasure, additional privileges, network or visible windows.

## Log

- 2026-12-24T13:02Z started
