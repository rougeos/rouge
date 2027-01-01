---
id: D25
title: Each user's folder holds exactly apps, config and user
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D114, D577]
specs:
  - specs/04-state-model.md
  - specs/03-app-model.md
  - specs/00-vision.md
---

# D25: Each user's folder holds exactly apps, config and user

Each user's home folder contains exactly three folders: `apps`, `config` and `user`. `user` holds everything the person thinks of as theirs, such as documents and downloads. Nothing can write directly into the home folder itself.

**Status:** decided on 2026-12-10 by the owner. On 2026-12-31 [D577](D577-home-holds-files-apps-config-and-trash.md) made the folders four: `user` becomes `files`, and `trash` stands beside it. The first version of this decision, the same day, placed the user's files directly beside `apps` and `config` and left the choice of level open (Q44); this version settled it. On 2026-12-11 [D114](D114-homed-behind-our-front-end.md) added two stated exceptions, which come with using systemd-homed: the root is briefly writable while an account change or sign-out is in progress, and it holds homed's two small files beside the three folders.

## Context

The founding brief: user files in the home folder, app files in one folder per app under `~/apps/`, system config in `~/config`, "no small files littered all over the place", and removing config and apps returns the system to a clean state.

The owner first sketched `apps`, `config`, `documents` and `downloads` side by side, and asked whether another level would make things easier. Then: "Like maybe ~/user for all things user. And no one can write to ~/ directly."

## Options considered

From [04-state-model.md](../specs/04-state-model.md) section 11:

| | Flat: `documents`, `downloads` and so on beside `apps` and `config` | One level down: `user/` |
| --- | --- | --- |
| Read-only home root | Works only if the set of user folders is fixed; letting a user add `projects` means letting anything create entries beside `apps` and `config` | Root fixed at three entries; users create anything inside `user/` |
| App and agent access | Mount everything except two folders, or keep a list of user folders current | One mount: `user/` |
| Snapshots, quota, backup, reset | One unit per user folder, or carve two folders out | One unit for the user's files; reset deletes the other two |
| Future system folders | Collide with names users chose | Room at the root |
| Cost | Shorter paths | One more path segment; the file manager can show `user/` as "Home" |

## Why

The owner proposed the extra level as the simpler design, and added that nothing writes to the home folder directly, in line with the brief's "no small files littered all over the place". The comparison above is the analysis behind "easier": one folder to grant, snapshot, back up and keep.

## Costs and accepted consequences

- The home root is owned by the system and read-only. Programs that ignore the standard XDG folder settings fail loudly when they try to write a dotfile there, instead of scattering files; every such program on the host is ours to fix.
- Flatpak keeps app data in `~/.var/app`, which cannot exist here. The earlier workaround, a symlink in the home folder, is ruled out, so a small Flatpak patch is needed unless another route is found (Q16).
- systemd-homed, the proposed account service, writes two hidden files into the home root. If "exactly three" must be literal, that argues for our own account service (Q52).

## Supersedes and superseded by

Nothing. It closed open question Q44. The meaning of `apps/<app>` was made precise by [D32](D032-app-folders-hold-data.md). Refined by [D114](D114-homed-behind-our-front-end.md), which closed Q52 with the two exceptions above. The Flatpak patch that lets apps run under this rule was decided in [D108](D108-flatpak-app-data-patch.md), which closed Q16.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) sections 1.1 (the folder), 9.3 (where XDG locations point) and 11 (flat versus one level down).
- [03-app-model.md](../specs/03-app-model.md) sections 4 and 6 (the layout with Flatpak).
