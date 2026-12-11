---
id: D100
title: Off-machine backup is a launch feature
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D116]
specs:
  - specs/20-backup.md
  - specs/09-agent-safety-snapshots.md
---

# D100: Off-machine backup is a launch feature

Off-machine backup ships with the first release. It is as simple as Time Machine and built on filesystem snapshots.

**Status:** decided on 2026-12-10 by the owner. Only the requirement is decided. The design in [20-backup.md](../specs/20-backup.md) was a proposal awaiting the owner (Q102). On 2026-12-11 its core was decided in [D116](D116-backup-design.md): one encrypted, deduplicating format (restic's) for every destination, read from local snapshots, with an external drive and S3-compatible storage at launch. The smaller questions stay open, and nothing in the design is tested.

## Context

Local history ([D37](D037-safe-agent-work.md) to [D39](D039-history-covers-everything.md)) lives on the same disk as the files it protects, so it does nothing against a failed, lost or stolen disk. The snapshot design asked the owner whether off-machine backup was in scope for the first version ([09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 15, question 8). The owner: "Yes, off machine backups, time-machine like in simplicity, based on fs snapshots, will be one of the launch features."

## Options considered

- Off-machine backup after launch, local history only at first.
- Off-machine backup at launch. Chosen.

## Why

The owner gave the requirement without a separate reason. The snapshot spec's own case for it is that snapshots are not a backup: history is on the same disk.

## Costs and accepted consequences

The proposed design, not decided, shows the scale of the work: a backup service, key handling, drive and cloud destinations, settings and status, a merged version timeline in the file manager, and restoring an account during first-time setup. Its main choices, all open:

- One encrypted, deduplicating backup format (restic's) for every destination, reading from the local snapshots, instead of sending btrfs snapshots directly, which have no encryption or resume and need btrfs at the far end.
- Launch destinations: an external drive and S3-compatible cloud storage, with network shares later.
- Each user has their own backup, opened by their password, a recovery key, or a key kept on the machine for unattended runs.
- Backups run hourly while the user is signed in and once at sign-out; a consequence of per-user encryption ([D28](D028-verified-os-encrypted-users.md)) is that a signed-out user cannot be backed up.

"Based on fs snapshots" holds in the proposal in this sense: each backup starts from a local snapshot, which makes the copy consistent while the user keeps working; the transfer format is separate.

## Supersedes and superseded by

Nothing. It closed open question Q101. Earlier specs that call off-machine backup "a later item" predate it. Refined by [D116](D116-backup-design.md), which chose the mechanism and the launch destinations.

## Where the detail lives

- [20-backup.md](../specs/20-backup.md): the proposed design, its alternatives, prior art and eleven questions for the owner (section 13).
- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 8: what local snapshots cannot do.
