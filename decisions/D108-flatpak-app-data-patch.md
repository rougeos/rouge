---
id: D108
title: We carry a small Flatpak patch so app data lives in apps/<app>/, and offer it upstream
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/03-app-model.md
  - specs/04-state-model.md
  - specs/proofs/file-plan.md
---

# D108: We carry a small Flatpak patch so app data lives in apps/<app>/, and offer it upstream

We patch Flatpak so that each app's private data lives in `apps/<app>/` inside the user's folder, and the root of that folder stays read-only as [D25](D025-three-folders.md) requires. We offer the patch to the Flatpak project. Further patches to Flatpak may follow.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. It closed open question Q16. The patch is not written yet.

## Context

Flatpak, the app model ([D21](D021-flatpak.md)), keeps each app's private data in `~/.var/app/<app>` and creates that folder every time an app starts. Under D25 the root of a user's folder holds only `apps`, `config` and `user`, and nothing can write there. [D32](D032-app-folders-hold-data.md) says an app's data belongs in `apps/<app>/`.

The proof experiment ([proofs/file-plan.md](../specs/proofs/file-plan.md), step 3; Flatpak 1.18.6 on Fedora, in a VM, with no graphical session) showed that with the root read-only, no Flatpak app starts at all: Flatpak stops with `mkdirat(.var): Read-only file system`. Flatpak 1.18.6 has no option to move the data folder, and the location is still hard-coded on Flatpak's main branch (checked 2026-12-03). Three ways around it were tried or weighed ([03-app-model.md](../specs/03-app-model.md) section 4.4):

- A fake home folder per app: failed in the proof.
- A symbolic link `~/.var` in the root: ruled out by D25, since it would be a fourth entry.
- A helper running as root that starts each app in its own mount namespace, a private view of the filesystem in which the app's data folder appears where Flatpak expects it: worked in the proof, without a graphical session.

A second finding points the same way. Flatpak ignores a system-wide permission override for apps installed per user, so the override that limits every app to `~/user` (`~/files` since D577) has to sit in the user's own installation, under `config/`, where the user can edit it.

## Options considered

| | A. Carry a Flatpak patch | B. Root helper, a mount namespace per app |
| --- | --- | --- |
| What it is | An app data directory option (about three places in the code, an estimate), plus applying the system-wide override to per-user installations | Our own small launcher, run as root on every app start |
| Proven | No: not built yet | Yes, without a graphical session |
| Where the global override lives | In the system installation, generated from the image, out of the user's reach | In the user's installation, with the helper mounting a read-only copy over it (not tested) |
| Costs | A patch to carry and rebase on every Flatpak release until upstream takes it | A root process on every app launch; every way an app is started must go through it |

The question put to the owner was: "Carry a small patch so app data lives in `apps/<app>/`, and offer it upstream. Recommended: yes."

## Why

The owner: "Yes. We might have to patch other things in flatpak, I think when installing from OCI remotes it's missing the code to run client-side remote resource fetches for examples."

The orchestrator's reasons for the patch, from the spec: it adds no root process to every app launch, it keeps Flatpak's own launch paths, and it keeps the global override out of the user's reach.

The owner's second sentence is an expectation, not a verified finding. It is recorded as open question Q112.

## Costs and accepted consequences

- The patch has to be written, and carried and rebased on every Flatpak release until upstream accepts it. Upstream may not accept it; the spec rates that risk as medium. Flatpak Next, a planned redesign of Flatpak's storage, is the natural place for it upstream.
- Until the patch exists, the root helper (route B) is the fallback and can carry early work.
- Further patches may be needed (Q112). Each one adds to what we carry.
- Not tested: an app started through the patched Flatpak under a compositor, with the GPU and the file chooser ([03-app-model.md](../specs/03-app-model.md) section 11, step 3).

## Supersedes and superseded by

Supersedes nothing. It refines [D21](D021-flatpak.md) (Flatpak is used with a patch of ours), and it is how [D25](D025-three-folders.md) and [D32](D032-app-folders-hold-data.md) are met for apps. It closed Q16 and opened Q112.

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md) section 4.4 (the routes and their costs) and section 5 (where the global override lives).
- [04-state-model.md](../specs/04-state-model.md) section 9.1.
- [proofs/file-plan.md](../specs/proofs/file-plan.md) step 3: the proof results.
