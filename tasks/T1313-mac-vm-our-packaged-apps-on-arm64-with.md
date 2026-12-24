---
id: T1313
title: mac-vm: our packaged apps on arm64, with the app repository's disk
status: in-progress
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T08:15Z
parent: T1312
---

## Goal

The arm64 test machine on the Mac (mac-vm test) can run the tests of our apps' delivery, DL1 to DL5.

They need the app repository of the same build on a disk of its own. The x86_64 job makes that disk from app-repo-x86_64; the Mac's tool has no such step for app-repo-aarch64, so nobody has ever installed or opened one of our packaged apps on arm64.

Apps does the run (T1312).

## Done when

- [ ] One command takes a run's number, fetches its arm64 image and app repository, and runs DL1 to DL5 in a machine that is thrown away
- [ ] It says which commit the image and the tests are of, and refuses an image and a repository of two different runs
- [ ] Run once by the agent up to DL1; the command and the run's number are given to Apps

## Log

- 2026-12-24T07:32Z started
- 2026-12-24T07:38Z The command is written: mac-vm test-delivery RUN_ID, on branch base/arm64-apps.
  - It fetches the arm64 image and the app repository of one run by their artifact ids, checks their digests, says both commits, and refuses kept downloads of another run.
  - Its first trial waits for the end of another agent's virtual machine.
- 2026-12-24T08:15Z The command's first two trials found three faults of the tool, all repaired on the branch.
  - OrbStack's share cut the app disk short, so it did not mount in the machine.
  - A kept download was used up by the import; it is now linked first.
  - The mount of the new disk's first partition could come too early; it is tried again.
  - No result of DL1 to DL5 on arm64 yet. The third trial runs.
