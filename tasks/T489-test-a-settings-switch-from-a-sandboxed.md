---
id: T489
title: Test a Settings switch from a sandboxed React provider
status: in-progress
owner: Settings prototype agent
area: apps
created: 2026-12-22
updated: 2026-12-22T13:29Z
parent: T398
---

## Goal

The owner chose the trial in T398. Start with a synthetic provider using native Kit rows. Keep credentials, network access and real accounts outside the trial.

## Done when

- [ ] Exercise one switch and related status with a stalled provider, confirmed change, refusal and retained focus.
- [ ] Update a signed test package to add a row. Check search, old replies, unsupported versions and removal without restarting Settings.

## Log

- 2026-12-22T13:23Z assigned: apps coordinator
- 2026-12-22T13:24Z First prove two-way communication from the host with no extra permissions on the image. Use a test deployment for one user. Keep the renderer trial separate from first-party credentials.
- 2026-12-22T13:28Z started
- 2026-12-22T13:28Z The existing Kit test host can capture real React commits without a native module. Agreed on a private single-switch snapshot and revision with the UI trial.
- 2026-12-22T13:29Z The child loaded the workspace React renderer and emitted the initial Mail switch and status together. The fixture uses Kit’s existing test hook, with no window or native module.
