---
id: T626
title: The owner's Mac is 97 % full: prune the build folder, and keep it from filling again
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-26T17:54Z
---

## Goal

Measured on 2026-12-23: the owner's Mac had 69 GiB free of 1.8 TiB (97 % full), and an agent's BuildStream fetch failed twice on it ('Cache too full').

The project's build folder held 846 GB: the desktop's macOS build outputs 480 GB, the Mac work's test folder 98 GB, worktrees 44 GB (the apps' largest), and several folders of finished tasks between 10 and 26 GB each.

Each coordinator prunes its own; nobody deletes another's folder. Then a rule so that it does not come back: what a finished task may leave under build/, and a check that says who holds what.

## Done when

- [x] Each area has said what it freed; free space is above 300 GiB or the owner knows why not
- [x] My own stale VM disks, merged worktrees and review folders are removed
- [x] A command lists the build folder by owner and size, and agents/machines.md says what a finished task may leave

## Log

- 2026-12-23T05:39Z Coordinator: removed of my own, 44 GB: the disks of an early proof VM (2026-12-10), of the two finished trials' Mac VMs (no-TPM and the power-cut one) and of the Mac VM tool's image of 2026-12-18. Free went from 69 to 112 GiB. The three other coordinators are told their folders and sizes; the Mac coordinator is pruning its test folder now
- 2026-12-23T05:41Z Coordinator: my own merged worktrees (ten), their local branches, and my finished review and trial folders are removed; the three merged remote branches (base/versions, base/next, base/audio-dsp) are deleted with their twelve cache entries. Kept, unmerged: the worktrees of base/cut-saves, base/who and the power-cut trial. The repository has 227 worktrees in all, most of them other areas'
- 2026-12-23T05:41Z Coordinator: the Mac coordinator freed about 57 GiB of its own (its test folder from 98 to 24 GB, a duplicate BuildStream cache in a worktree, two old kernel trees, merged worktrees); it reports 183 GiB free. Still to hear from: the desktop coordinator (480 GB of macOS build outputs, and 156 agent worktrees) and the apps coordinator
- 2026-12-23T05:43Z Coordinator: measured read-only, the desktop session's agent worktrees: 156 of them, 85 GB. Told to the desktop coordinator with its other figure. Free now: 186 GiB
- 2026-12-23T05:44Z Kit coordinator: build/kit-mac's 480 GB is what du counts, not what the disk holds: each worktree's build folder there is a copy-on-write clone of the main one. Ten of finished work removed (225 GB by du): 22 GB really freed, 163 to 185 GiB. Four older folders being measured; the agents' worktrees of done tasks are gone through one by one (done task, branch on the remote at the same commit, clean tree), not in bulk.
- 2026-12-23T05:45Z Coordinator: a correction to my first figures. The desktop coordinator measured that build/kit-mac's target folders are APFS clones: du counted 480 GB, but removing ten of them (225 GB by du) freed 22 GB. So du overstates any folder made of clones, and the project's folder is not 846 GB of real use; free space before and after is the measure.
  - The larger holder, measured: OrbStack's disk, 451 GB. The five Linux machines are 305 GB (the base's 105, the desktop's four 200), and Docker's images and build cache about 219 GB, of which 118 GB is reclaimable by Docker's own count; most of those images are from other work on this Mac (11 to 15 days old), so pruning them is the owner's call.
  - Removed of my own inside the base's machine: 17 GB (a graphics trial's build cache, an old image archive, a finished task's folder)
- 2026-12-23T05:58Z Kit coordinator, 2026-12-23, what the framework's side freed on the development Mac, by free space before and after (not by the size tool, which counts shared copies in full):
  - Mac build caches of finished tasks' worktrees: 22 GB (the size tool said 225; the folders are copy-on-write copies of one build).
  - Old folders of finished tasks inside the framework's Linux machine, then a trim of its disk: 93 GB (232 to 325 free).
  - Three finished tasks' folders under build/ (the pictures a document points to kept): 52 GB.
  - 44 worktrees of finished tasks, removed one by one without force: 33 GB.
  - Free space went from 163 to 389 GiB.
  - A mistake of mine: the list of 49 worktrees held three that were not of finished tasks. One, of an agent at work, was refused by git and is intact; two, of agents waiting, were clean with their heads on the remote, were removed, and are created again at the same commits. Nothing was lost.
  - build/macos-rune is not a leftover: it holds the Mac's Rust toolchain and package cache, in use by every Mac build. It stays.
- 2026-12-23T05:58Z Coordinator: the desktop coordinator's figures, by free space: 226 GiB freed on its side (22 from Mac build caches, 93 from old folders inside its build machine with a trim, 52 from three finished tasks' folders, 33 from 44 finished worktrees). build/macos-rune is its Mac toolchain and package cache, in use, and is not a leftover. Free now: about 385 GiB, from 69. Left for the owner, told by the desktop coordinator and by me: three old comparison machines (66 GB) and Docker's unused cache and images (up to 118 GB)
- 2026-12-23T05:58Z checked: Each area has said what it freed; free space is above 300 GiB or the owner knows why not
- 2026-12-23T05:58Z checked: My own stale VM disks, merged worktrees and review folders are removed
- 2026-12-23T05:58Z Coordinator: removed three more folders of my finished tasks (the 16k-pages trial, the variants proposal's scratch, a proof's leftovers: 10.5 GB) and the default-apps reading's VM (5.5 GB). Not removed because I cannot name its owner: build/vm (a UTM machine of 2026-12-18, 7.2 GB, and downloads of 2026-12-10); no task names it
- 2026-12-23T06:12Z Coordinator: the apps coordinator's inventory: nothing removed on its side (3.99 GiB of reproducible outputs and 2.77 GiB of archives kept with their proofs). The volume has 458 GiB free
- 2026-12-24T18:23Z checked: A command lists the build folder by owner and size, and agents/machines.md says what a finished task may leave
- 2026-12-24T18:25Z unchecked: A command lists the build folder by owner and size, and agents/machines.md says what a finished task may leave
- 2026-12-24T18:25Z unchecked: Each area has said what it freed; free space is above 300 GiB or the owner knows why not
- 2026-12-24T18:38Z Read again: 228 GB free, 88 % full. The build folder shows 776 GB, but the framework's compile folders in it are clones of one another: removing ten of them (230 GB by count) freed about 7 GB.
  - Kit has built what keeps them from coming back. Kit's question to the owner about three old machines and Docker's unused part frees the most, up to 190 GB.
  - Not found: what took the 230 GB since the 22nd. The size of OrbStack's own disk image cannot be read from here.
- 2026-12-24T18:38Z checked: A command lists the build folder by owner and size, and agents/machines.md says what a finished task may leave
- 2026-12-25T00:46Z 175 GB free at 00:46Z (213 at 23:25Z). What grew: two new disk images for the laptop's reading (24 GB) and the trials of two OS agents, which remove theirs. Mac was told which older images could go; T1488 is the larger part, with the owner.
- 2026-12-26T17:54Z checked: Each area has said what it freed; free space is above 300 GiB or the owner knows why not
- 2026-12-26T17:54Z done

## Result

301 GB are free on 2026-12-26, against 175 the day before. A finished task removes what it left, and a command lists the build folder by owner and size.
