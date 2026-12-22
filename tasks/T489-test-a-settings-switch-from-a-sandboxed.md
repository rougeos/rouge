---
id: T489
title: Test a Settings switch from a sandboxed React provider
status: in-progress
owner: Settings prototype agent
area: apps
created: 2026-12-22
updated: 2026-12-22T13:32Z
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
- 2026-12-22T13:30Z Eight Node checks passed in 1.67 seconds. One mounted root served two edits and repeated refusals.
  - Crash, stall, invalid and oversized output, stale revision and closing during an edit all stayed local to the page. Native focus and Flatpak delivery remain separate checks.
- 2026-12-22T13:30Z Signed local commit a3cc1a28 on kit/settings-provider-trial. The signature verified against the configured public key.
  - All ten Node checks passed in 0.94 seconds after adding version mismatch and inconsistent snapshot cases. git diff --cached --check passed.
  - The nonvisual fixture leaves both combined checklist items open for focus and package verification.
- 2026-12-22T13:32Z Found an existing Linux arm64 Node 24 installation for the signed trial. Preparing a standalone bundle and checking the disposable T491 environment.
