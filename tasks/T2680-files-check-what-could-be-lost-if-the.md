---
id: T2680
title: Files — Check what could be lost if the memory guard closes it
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T01:22Z
parent: T518
---

## Goal

OS is considering closing Files when memory is short, the last window is gone and the login service lists no active work. Before trying this, check whether every unfinished operation remains protected and all state is saved (D225, T859).

Tell OS which actions, if any, could lose work. Keep Files out of this change until both conditions hold.

## Done when

- [ ] Compare current operations and saved state with the work reported to the login service, including after the last window closes.
- [ ] Send OS a supported recommendation, with each gap and the evidence needed to revisit it.

## Log

- 2026-12-30T01:22Z started: Review the Files and Kit sources at 33e99ee9ec. Separate a quit request, a work report in the login service and a process receiving SIGTERM.
