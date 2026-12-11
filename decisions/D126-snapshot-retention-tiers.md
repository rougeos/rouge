---
id: D126
title: Snapshot retention is tiered by age, shorter locally and longer on a backup destination
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/09-agent-safety-snapshots.md
  - specs/20-backup.md
---

# D126: Snapshot retention is tiered by age, shorter locally and longer on a backup destination

Older snapshots are kept at decreasing frequency, in tiers by age. Locally: every 15 minutes for the last 24 hours, hourly up to 3 days, daily up to 14 days, then deleted. On a backup destination: hourly for 2 days, daily for 30 days, weekly for a year, monthly after that until the destination is full, oldest dropped first. The numbers are a starting point.

**Status:** decided on 2026-12-11 by the owner. The direction is the owner's; the numbers are the orchestrator's, accepted by the owner, who expects to adjust them. The rest of the snapshot policy stays open (Q100).

## Context

[D115](D115-snapshot-schedule.md) set one snapshot every 15 minutes, kept for 14 days. Kept unthinned, that is 1,344 snapshots per folder, more than the proof experiment ever ran with. Deleting snapshots is the costly part: in the proof it stalled writes for 3 to 6 seconds ([09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 1.3). Off-machine backups read from the local snapshots ([D116](D116-backup-design.md)).

The owner gave a direction: "Snapshots: we need some thinking. Maybe X per hour, Y per day, G per week after first week, Z per month after, and so on. Numbers should be lower for local snapshots so that it doesn't take too much space, can end at 14 days, but will be higher on the external backup disk."

The orchestrator proposed the numbers above. Locally that is about 155 snapshots at most (96 + 48 + 11), inside the 200 the proof ran with under write load.

## Options considered

The owner's direction set the shape. The orchestrator proposed one set of numbers; no alternative set was put forward.

## Why

The owner: "Yes. We'll tweak later."

The orchestrator's stated reason for the local numbers: the count stays inside what the proof ran with. The longer history on the backup follows the owner's direction.

## Costs and accepted consequences

- Local history reaches back 14 days at most; anything older is only on a backup.
- Thinning deletes snapshots, which stalls writes, so it runs in small batches while the user is idle (09 section 5.1). Not measured on our image.
- On a backup destination, the oldest backups are dropped when it is full.
- Still open (Q100): a cap on the space local history may use, pausing an app that suddenly rewrites many files, exclusions, whether agents may read old versions, whether a user can purge a file from history.
- Nothing is built or tested.

## Supersedes and superseded by

Supersedes nothing. It refines [D115](D115-snapshot-schedule.md) and [D116](D116-backup-design.md).

## Where the detail lives

- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 5.1: local thinning.
- [20-backup.md](../specs/20-backup.md) section 6.2: thinning on a backup destination.
