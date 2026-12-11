---
id: D116
title: One encrypted backup format, read from snapshots; external drive and S3-compatible storage at launch
status: refined
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D126]
specs:
  - specs/20-backup.md
  - specs/09-agent-safety-snapshots.md
---

# D116: One encrypted backup format, read from snapshots; external drive and S3-compatible storage at launch

Off-machine backup uses one encrypted, deduplicating backup format, restic's, for every destination, and reads from the local snapshots. At launch the destinations are an external drive and S3-compatible cloud storage.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. Only this is decided. The smaller questions in [20-backup.md](../specs/20-backup.md) section 13 stay open (Q102). Nothing in the design is tested.

## Context

Off-machine backup is a launch feature, as simple as Time Machine and built on filesystem snapshots ([D100](D100-off-machine-backup.md)). The local history of snapshots ([D38](D038-live-files-with-undo.md), [D39](D039-history-covers-everything.md)) is on the same disk as the files, so it does not help when the disk is lost.

Terms:

- **restic:** a mature open-source backup program. Its **repository format** splits files into pieces, stores each piece once (**deduplication**: unchanged data is never sent twice), and encrypts everything before it leaves the machine.
- **S3-compatible storage:** cloud storage that speaks the protocol of Amazon's S3 service. Many providers and self-hosted servers do.
- **btrfs send/receive:** btrfs's own way of copying a snapshot to another btrfs filesystem.

The question put to the owner was: "One encrypted backup format reading from snapshots; external drive and S3-compatible storage at launch. Recommended: yes."

## Options considered

From [20-backup.md](../specs/20-backup.md) section 2:

1. **btrfs send/receive of snapshots.** Very efficient, but its stream carries no encryption, cannot resume after an interruption, needs btrfs at the destination, and its chain of increments can break in ways a user cannot fix. For the cloud it would need a second mechanism.
2. **A restic-format repository, read from a snapshot.** Recommended.
3. **Backing up each user's encrypted folder image itself.** Hard to restore one file from.

## Why

The owner: "Yes." No reason was recorded beyond accepting the recommendation.

The orchestrator's reasons, from the spec: it is the only option that covers every destination with one mechanism; it encrypts, with several keys that map onto the user's password, recovery key and a key kept on the machine; it survives interruptions; and it has no chain to break. Reading from a snapshot keeps D100's "built on filesystem snapshots": the snapshot makes the copy consistent while the user keeps working. For destinations, a drive is the Time Machine case, and S3-compatible storage is the one way at launch to get a copy out of the house.

## Costs and accepted consequences

- restic is written in Go. Whether freedesktop-sdk provides Go as a build element is not verified; if not, a Go toolchain is one more element of ours ([D18](D018-from-source-base.md)).
- Each run scans the snapshot's metadata. Its cost on real data is not measured.
- Network shares are not at launch. When they come is open.
- The design around the format is a proposal, not decided: per-user backups opened by password, recovery key or a machine key; hourly runs while the user is signed in; restore flows. Retention on the destination was set later the same day ([D126](D126-snapshot-retention-tiers.md)). The questions in section 13 stay open, among them whether the password alone may open a cloud backup and whether there will be a hosted service.
- The format is the decision; the program may change. The spec proposes restic at launch and a Rust library reading the same format later.
- Nothing is tested.

## Supersedes and superseded by

Supersedes nothing. It refines [D100](D100-off-machine-backup.md) by choosing the mechanism and the launch destinations. Refined by [D126](D126-snapshot-retention-tiers.md), which sets how long backups are kept.

## Where the detail lives

- [20-backup.md](../specs/20-backup.md): section 2 (the mechanisms compared), section 4 (destinations) and section 13 (the questions still open).
- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 8: what local snapshots cannot do.
