---
id: T1313
title: mac-vm: our packaged apps on arm64, with the app repository's disk
status: done
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T08:54Z
parent: T1312
---

## Goal

The arm64 test machine on the Mac (mac-vm test) can run the tests of our apps' delivery, DL1 to DL5.

They need the app repository of the same build on a disk of its own. The x86_64 job makes that disk from app-repo-x86_64; the Mac's tool has no such step for app-repo-aarch64, so nobody has ever installed or opened one of our packaged apps on arm64.

Apps does the run (T1312).

## Done when

- [x] One command takes a run's number, fetches its arm64 image and app repository, and runs DL1 to DL5 in a machine that is thrown away
- [x] It says which commit the image and the tests are of, and refuses an image and a repository of two different runs
- [x] Run once by the agent up to DL1; the command and the run's number are given to Apps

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
- 2026-12-24T08:31Z Pushed as 9e2b96b51 on base/arm64-apps. The command: os/tools/mac-vm test-delivery RUN_ID.
  - With run 51523003288 (4f9997b20) DL1 to DL4 pass on arm64; the tests take 222 s, the whole 15 min 39 s from kept downloads.
  - DL5 is not passed: the test read the trial window's place before the window had one. It now waits; not run since. Apps' run is the first with it.
- 2026-12-24T08:32Z The branch is read by the coordinator. Apps runs the command next; its run is also the first of the corrected DL5. When that passes, it goes to main.
- 2026-12-24T08:54Z Apps' own run with the correction: DL1 to DL5 pass on arm64 (run 51523003288, tests of 9e2b96b51). The docs say so. On x86_64 the corrected DL5 has not run yet.
- 2026-12-24T08:54Z All five checks, DL1 to DL5, pass on arm64: run by Apps with the command of this task against the published image of 4f9997b20 and the repaired test. The coordinator read the results and looked at the picture of Files. It is on main with this commit.
- 2026-12-24T08:54Z checked: One command takes a run's number, fetches its arm64 image and app repository, and runs DL1 to DL5 in a machine that is thrown away
- 2026-12-24T08:54Z checked: It says which commit the image and the tests are of, and refuses an image and a repository of two different runs
- 2026-12-24T08:54Z checked: Run once by the agent up to DL1; the command and the run's number are given to Apps
- 2026-12-24T08:54Z done

## Result

Our packaged apps are tested on arm64 with one command on the Mac, and all five checks pass.
