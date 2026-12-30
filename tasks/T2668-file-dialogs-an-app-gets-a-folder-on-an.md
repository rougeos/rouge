---
id: T2668
title: File dialogs: an app gets a folder on an external disk, never the whole disk
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T03:32Z
---

## Goal

The owner decided that an app gets no whole external disk, only a folder on it (D456, the third rule). The part of the desktop that hands folders to apps is older than that and still gives the whole one, if the person picks it. Its page says so too. It should follow the decision.

## Done when

- [x] An app that asks for a folder is not given an external disk as a whole, by the mount itself and not by its path alone; a folder on it is given as before
- [x] The page on file dialogs says the same, with what a network share or a disk of the computer's own does
- [ ] Files says in the dialog that a folder on the disk has to be chosen, before the person can confirm (Apps)

## Log

- 2026-12-30T00:18Z started
- 2026-12-30T00:20Z Apps looked at the dialog in the product: it gives files alone today, and no external disk is in it. So no app can get a whole disk now; the rule is repaired before folders are offered. The words in the dialog come with the folder design (T2669).
- 2026-12-30T00:33Z Repair pushed to kit/t2668-whole-disk: the top of an external disk is told by its mount (statx and the kernel's list of mounts) and by its path; unit tests with real mounts in a namespace. Running: hosted jobs on both processors, and the mounts test in a build machine.
- 2026-12-30T01:05Z Hosted jobs gh-52648579882 (arm64) and gh-52648610665 (x86_64): unit tests and clippy pass, check.py and dialogs.py without the front end pass; the real-mount test is UNJUDGED there (no namespace in the container). It passed on arm64 in a build machine and was seen red. Waiting for the build lock for the btrfs subvolume case and the checks with the front end.
- 2026-12-30T01:30Z On a build machine (arm64): the real-mount test passes, on a real btrfs subvolume too, and was seen red without the mount rule, with the old path rule, and as before the repair; check.py and dialogs.py with the front end pass. Branch kit/t2668-whole-disk at 73a0a5df49 is ready for review. Open: the framework's pinChoice (kit/crates/core, file_requests/choice.rs) has a copy of the old list and still accepts a disk's top, which Files' sentence needs first.
- 2026-12-30T01:30Z The portal's half is read and joined into kit/joint-78. Next in the same task: the framework's own copy of the list, which decides while the dialog is open, gets the same rule.
- 2026-12-30T02:03Z The framework's copy has the same rule (7fba9ab6bb on kit/t2668-whole-disk, joint-78 merged in): pinChoice answers notAllowed for a disk's top; both tests read one list of cases.
  - Hosted: gh-52658545374 and gh-52658564302 (unit tests, portal clippy), gh-52658976994 and gh-52658994090 (kit-core clippy), arm64 and x86_64, all pass; the mount tests are UNJUDGED there. On a build machine (arm64) they pass, a btrfs subvolume included, and were seen red.
  - Not run yet: the new step in kit/tests/ci/fs-volumes.sh, which judges them on both processors in a kit run.
- 2026-12-30T02:04Z checked: An app that asks for a folder is not given an external disk as a whole, by the mount itself and not by its path alone; a folder on it is given as before
- 2026-12-30T02:04Z checked: The page on file dialogs says the same, with what a network share or a disk of the computer's own does
- 2026-12-30T02:04Z Both halves are read and in kit/joint-78 (7fba9ab6bb): the portal and the framework's list agree, and one file of cases holds them to it. Left: the sentence in Files' dialog, which is Apps' (with T2669).
- 2026-12-30T03:32Z On main with the desktop's 78th build (4a6fe5f21b), 2026-12-30: green in every job on both processors (kit run 52663864143, desktop run 52662798587).
