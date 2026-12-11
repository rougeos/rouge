---
id: D115
title: For now, a snapshot every 15 minutes, kept for 14 days
status: refined
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D126]
specs:
  - specs/09-agent-safety-snapshots.md
  - specs/proofs/file-plan.md
---

# D115: For now, a snapshot every 15 minutes, kept for 14 days

For now, each user's folder gets one snapshot every 15 minutes, and snapshots are kept for 14 days. Snapshots tied to agent activity wait until agents exist. The rest of the snapshot policy stays open.

**Status:** decided on 2026-12-11 by the owner, who simplified the orchestrator's proposal. Retention tiers were decided later the same day in [D126](D126-snapshot-retention-tiers.md). The remaining questions are Q100.

## Context

A **snapshot** is a frozen, read-only copy of a folder. On btrfs ([D36](D036-btrfs.md)) it costs almost nothing to take, because it shares its data with the live folder until something changes. Agents work on the user's live files and snapshots make their work undoable ([D38](D038-live-files-with-undo.md)); history covers the whole user folder ([D39](D039-history-covers-everything.md)).

The proposal put to the owner was: "Every minute while an agent writes, every 15 minutes otherwise, 14 days of history, capped at 30% of the folder. Recommended: yes." The spec also proposed snapshots at each agent task's start and end, thinning (all snapshots from the last hour, one per hour for a day, one per day for 14 days), a floor of free space below which history gives way, and pausing an app that suddenly deletes or rewrites many files ([09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) sections 1.4 and 5).

The proof experiment ([proofs/file-plan.md](../specs/proofs/file-plan.md) step 7; Fedora, in a VM, on a heavily loaded host, so times are noisy) measured: taking a snapshot under 60 ms when idle and up to 1.3 s under write load with 200 snapshots present; deleting snapshots stalls writes for 3 to 6 seconds; after deleting 523 snapshots the space came back only after 251 seconds; with about 45 MB of changes per snapshot, a 40 GB test folder filled at about 500 snapshots.

## Options considered

1. **The proposal,** with faster snapshots during agent work, thinning and a space cap.
2. **A fixed 15-minute schedule kept for 14 days,** with agent-related snapshots later. Chosen.

## Why

The owner: "Let's just do 15min / 14 days for now. We'll see how agents interact with it later."

Later the same day the owner gave a direction on retention, not yet numbers: "Snapshots: we need some thinking. Maybe X per hour, Y per day, G per week after first week, Z per month after, and so on. Numbers should be lower for local snapshots so that it doesn't take too much space, can end at 14 days, but will be higher on the external backup disk." The orchestrator then proposed numbers, which the owner accepted as a starting point ([D126](D126-snapshot-retention-tiers.md)): locally, every 15 minutes for the last 24 hours, hourly up to 3 days, daily up to 14 days, about 155 snapshots at most; on the backup, hourly for 2 days, daily for 30 days, weekly for a year, then monthly until the destination is full.

## Costs and accepted consequences

- **Not decided here:** thinning inside the 14 days (set by D126); a cap on the space history may use and a floor of free space; pausing an app that rewrites many files; exclusions; whether agents may read old versions; whether a user can purge a file from history. All remain open (Q100).
- **The count.** One snapshot every 15 minutes for 14 days is 4 × 24 × 14 = 1,344 snapshots per folder if none is thinned, more than any count the proof ran with (200 under write load, 523 deleted at once). The tiers of D126 bring this to about 155 at most.
- **Deleting snapshots is the costly part.** Every snapshot taken must later be deleted, and deletion stalls writes, so it has to run in small batches while the user is idle (09 section 5.1).
- **A file created and deleted within 15 minutes may be in no snapshot.** The one-minute cadence during agent work, which [D38](D038-live-files-with-undo.md) relied on to narrow this window, is deferred.
- "Undo this task" needs snapshots at task boundaries, which wait with the rest of the agent-related schedule.

## Supersedes and superseded by

Supersedes nothing. It refines [D38](D038-live-files-with-undo.md) and [D39](D039-history-covers-everything.md) by setting a first schedule and retention. Refined by [D126](D126-snapshot-retention-tiers.md) (retention tiers). Q100 remains open for the rest.

## Where the detail lives

- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 1 (cost and schedule), section 5 (retention and space) and section 11 (the proof).
- [proofs/file-plan.md](../specs/proofs/file-plan.md) step 7: the measurements.
