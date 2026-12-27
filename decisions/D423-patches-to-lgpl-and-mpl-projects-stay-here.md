---
id: D423
title: Our patches to projects under the LGPL or the MPL stay in this repository, each folder with a notice
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D122]
specs:
  - os/docs/upstream.md
---

# D423: Patches to LGPL and MPL projects, with notices

The changes we make to other projects are kept in this repository as patch files, also when the project is under the LGPL or the MPL. Each folder of patches has a `NOTICE` that names the project and its license. Such a patch is under that project's license, not under our MIT license.

**Status:** decided on 2026-12-26 by the owner, answering task T888 with the first of three options, as recommended.

## Context

The repository's own code is under MIT (D122). The owner had decided that changes to other projects are vendored here where possible, so that the build depends on few other repositories. A patch changes another project's files, so it stays under that project's license. That had not been said anywhere, and had not been put to the owner.

It concerned our patches to Flatpak (LGPL 2.1 or later), which had been here without a notice since 2026-12-17. The next was a helper that lets X11 apps run (MPL 2.0).

## The options

1. Keep them here, with a notice in each folder naming the project and its license. Chosen.
2. Move them to forks of our own, as for the Mac's kernel, so that this repository is MIT only.
3. Keep Flatpak's here with a notice, and ask again for each new project.

## Why

The owner took the recommended option and gave no further reason. The reasons given with it were that nothing moves, and that each folder says plainly what is not MIT. Neither license reaches our own code. Both ask that our changes to their files stay open, which they are.

## What it covers, and what it does not

- Patches to projects under the LGPL or the MPL, and under more permissive licenses such as MIT and Apache 2.0.
- Not the GPL. No file under the GPL is in this repository (D195), and a patch to a GPL project is asked about on its own.
- Not code copied from such a project into our own. That would be a new question.

## Consequences

- A new folder of patches comes with its `NOTICE` in the same commit.
- The repository is under MIT but for these patches and the data that D221 names. Each such folder says so.

## Asked again: a fork for Flatpak?

On 2026-12-26 the owner asked whether our Flatpak patches belong in a fork, as the Mac's kernel does, and agreed that they stay here for now.

- They are nine patches that add about 1,400 lines to one release. The kernel's tree differs by 55 MB.
- A patch lands together with its permission list, its tests and its page, in one commit.
- What a fork would do better: seven of the nine change the same file, and Git would help carry them to a new version.

They have not been moved to a new Flatpak version yet. If that first move is hard, the fork is looked at again.

## Links

- [D122](D122-mit-license.md), [D195](D195-a-kernel-fork-of-our-own-for-the-mac-variant.md), [D221](D221-attribution-licensed-data-with-notices.md)
- [os/docs/upstream.md](../os/docs/upstream.md), the list of every change we carry
