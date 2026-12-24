---
id: D26
title: Apps get read-write access to all of the user's files
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D143]
specs:
  - specs/03-app-model.md
  - specs/04-state-model.md
  - specs/09-agent-safety-snapshots.md
---

# D26: Apps get read-write access to all of the user's files

Every app gets read-write access to everything in the user's `user` folder by default, rather than access only to the files the user picks.

**Status:** decided on 2026-12-10 by the owner. It confirms [D24](D024-app-access.md).

## Context

[D24](D024-app-access.md) said apps can access "user files". There were two readings (Q45):

- read-write access to the whole `user` folder;
- per-file grants: an app sees only the files the user opens through the system file picker, which Flatpak supports through its document portal.

Asked, the owner answered: "Yes, read/write access to user."

## Options considered

The two readings above. A "files only through the picker" switch remains available per app, for apps the user distrusts.

## Why

No reason was recorded.

## Costs and accepted consequences

Any installed app can read, change, encrypt or delete every document: ransomware-style damage, silent corruption, or reading documents and sending them out (61% of Flathub apps have network access). Mitigations, as proposed:

1. Continuous snapshots of the user's files with undo, the same mechanism that makes agent work safe ([D37](D037-safe-agent-work.md), [D38](D038-live-files-with-undo.md)).
2. A record of which app changed which file, so "undo everything this app changed" is possible.
3. Detecting an app that suddenly deletes or rewrites many files, pausing it and asking the user.
4. Store policy and curation (Q15).
5. Per-app tightening to picker-only access.
6. Off-machine backup ([D100](D100-off-machine-backup.md)).

None of these stops an app with network access from reading documents and sending them out. Only per-app tightening or per-app network policy (Q17) would.

## Supersedes and superseded by

Nothing. It closed open question Q45.

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md) section 5 (access rules and what this costs).
- [04-state-model.md](../specs/04-state-model.md) section 9.1.
- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md): the snapshot and attribution design that limits the damage.
