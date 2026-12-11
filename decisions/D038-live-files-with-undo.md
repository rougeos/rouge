---
id: D38
title: Agents work on live files, with continuous snapshots and undo
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D115]
specs:
  - specs/09-agent-safety-snapshots.md
  - specs/05-agent-runtime.md
---

# D38: Agents work on live files, with continuous snapshots and undo

Agents work directly on the user's real files, with continuous snapshots and undo. A smarter variant, in which an agent's changes pass through an overlay and reach the real files only after a snapshot, is left for when agent work starts.

**Status:** decided on 2026-12-10 by the owner. The overlay variant is a later question (Q103). A first snapshot schedule was set on 2026-12-11 ([D115](D115-snapshot-schedule.md)): every 15 minutes, kept for 14 days, with the faster cadence during agent work deferred.

## Context

To make agent work safe ([D37](D037-safe-agent-work.md)), the snapshot design compared two main models ([09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 2):

- **Model A, live files with undo.** Agents change files as on any machine; the user's apps see changes at once. The system snapshots the folder at each task's start and end and frequently while files change, records which agent or app changed which file, and offers "undo this task", which restores only that task's files and keeps the user's own edits.
- **Model B, a private copy per task.** The agent works on a writable snapshot; the user reviews and accepts its changes, whole or file by file.

## Options considered

- Model A by default (the spec's recommendation), with model B as a per-project "review first" option.
- Model B for every agent task.
- An overlay per agent, in which the agent sees the user's files through a layer that captures its changes, merged back after review ([05-agent-runtime.md](../specs/05-agent-runtime.md) section 3). The spec proposed replacing it with model B's writable snapshot.
- Per-file copies saved before each first write, and shadow git repositories, as some coding agents use. Kept as refinements or rejected.

## Why

The owner: "Yes to live files with snapshots." The owner then suggested that, since agents run in containers anyway, their changes could go through an overlay that touches the real files only after snapshotting, "but I think that can wait when we start agent work, which will be much later."

The spec's case for model A as the default: apps already write to the user's files live ([D26](D026-apps-read-write-user-files.md)), so the live-with-undo machinery is needed whatever agents do. Making review-first the default would add a second mechanism and a review after every task.

## Costs and accepted consequences

- The user can see half-finished work while an agent runs, and two agents on the same files can step on each other.
- Undo after the fact relies on the user noticing.
- It depends on attributing each change to its writer, through kernel file-change events, which has gaps to measure; changes that cannot be attributed are shown as "unknown writer", never guessed.
- A file created and deleted between two snapshots cannot be recovered; the proposed one-minute cadence during agent work bounds this.

## Supersedes and superseded by

Nothing. It closed open question Q59. The overlay idea is Q103. Refined by [D115](D115-snapshot-schedule.md). Under it, the one-minute cadence mentioned above is deferred, so for now a file created and deleted within 15 minutes may be in no snapshot.

## Where the detail lives

- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) sections 2 (the models), 3 (who changed what), 4 (undo) and 11 (the proof experiment).
