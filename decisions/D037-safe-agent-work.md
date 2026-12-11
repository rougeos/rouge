---
id: D37
title: The OS makes agent work safe; continuous snapshots are one means
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/09-agent-safety-snapshots.md
  - specs/05-agent-runtime.md
---

# D37: The OS makes agent work safe; continuous snapshots are one means

The OS must make it safe for agents to do work. Continuous snapshotting of the user's files is one of the means: what an agent changes can be seen and undone.

**Status:** decided on 2026-12-10 by the owner. The design is in [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md); parts of it are decided ([D38](D038-live-files-with-undo.md), [D39](D039-history-covers-everything.md)) and the remaining defaults are open (Q100).

## Context

Agents get read-write access to the user's files ([D23](D023-agent-access.md)), and so do apps ([D26](D026-apps-read-write-user-files.md)). An agent follows instructions written by a model that reads untrusted text all day, and the most common failure is plain accidental destruction: deleting the wrong folder, a botched change across many files, a command run against real data ([05-agent-runtime.md](../specs/05-agent-runtime.md) section 3). With btrfs ([D36](D036-btrfs.md)), snapshots are cheap.

## Options considered

The decision sets a goal and names one means. The ways to reach it are compared in the snapshot spec: working on live files with undo, working on a private copy that the user accepts, overlays, per-file copies at first write, and shadow git repositories (see [D38](D038-live-files-with-undo.md)).

## Why

The owner: "I want an OS that makes it safe for agents to do work, and continuous snapshotting will be one way."

## Costs and accepted consequences

- Snapshots need disk space, held by history, which must give way to the user's own files.
- Undo that keeps the user's own work needs a record of who changed which file; that is built from kernel file-change events, attributed to each agent and app.
- **What snapshots cannot do**, stated plainly in the design: undo anything that leaves the machine (an email sent, a commit pushed, a cloud resource deleted, money spent), unread a file that was sent out, or protect a stolen credential. Those are handled by other layers: no access to settings or app data by default, network allowlists, credentials held by the agent manager, approvals and an audit log.
- Snapshots are on the same disk, so they are not a backup; off-machine backup became a launch feature ([D100](D100-off-machine-backup.md)).

## Supersedes and superseded by

Nothing. Made concrete by [D38](D038-live-files-with-undo.md) and [D39](D039-history-covers-everything.md).

## Where the detail lives

- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md): the whole design, with what snapshots cannot make safe in section 8.
- [05-agent-runtime.md](../specs/05-agent-runtime.md) section 3: the threat model and the other safeguards.
