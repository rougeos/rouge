---
id: D39
title: History covers the whole user folder
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D115]
specs:
  - specs/09-agent-safety-snapshots.md
  - specs/20-backup.md
---

# D39: History covers the whole user folder

Snapshot history applies to everything in the user's folder: `user`, `apps` and `config`. Folders an agent cannot reach may be snapshotted less often; an agent with access to `user` only does not trigger snapshots of `apps`.

**Status:** decided on 2026-12-10 by the owner. The remaining snapshot defaults (schedule, retention, space budget) were open (Q100). On 2026-12-11 [D115](D115-snapshot-schedule.md) set a first schedule and retention: every 15 minutes, kept for 14 days. Thinning and the space budget are still open (Q100).

## Context

The snapshot design asked whether history should cover the user's files only or also app data and settings ([09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 6). It recommended covering all three, because agents can be granted access to app data and settings ([D23](D023-agent-access.md)), an app update can migrate its data badly, and a settings change can lock the user out of a network, while `apps` and `config` change far less than `user`.

## Options considered

- History for `user` only.
- History for all three folders, on the same schedule.
- History for all three, with folders snapshotted according to what can change them. Chosen.

## Why

The owner: "We can have history apply to everything, but maybe we'll snapshot the other folders less often depending on agent action (an agent with only user access doesn't need snapshots of apps)."

## Costs and accepted consequences

- More snapshots to manage, at low cost since `apps` and `config` change little.
- Re-downloadable content is excluded: the user's app installation under `config/cache` and container storage.
- Restoring an app's data together with the app's previous version gives "roll back this app update", with the store's cooperation.
- What has history is also what is backed up, in the proposed backup design ([20-backup.md](../specs/20-backup.md) section 1.1).

## Supersedes and superseded by

Nothing. Refined by [D115](D115-snapshot-schedule.md).

## Where the detail lives

- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 6 (scope) and section 5.4 (exclusions).
