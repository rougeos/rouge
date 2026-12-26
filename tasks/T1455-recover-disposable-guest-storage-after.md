---
id: T1455
title: Recover disposable guest storage after the arm64 checks
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T12:53Z
parent: T1429
---

## Goal

The test system currently has 57 GiB free. Measure the private copies kept by the completed Apps trials, preserve the source image and evidence and retire only stopped disposable disks.

## Done when

- [x] Confirm each candidate belongs to a completed execution, is stopped, has no open handle, differs from the source image and is not needed to replay the result. Leave pending guests, shared artifacts, branches and worktrees alone.
- [x] Measure reclaimed storage and repeat the offline verification without the temporary copies. Separate nominal disk allocation from observed free space.

## Log

- 2026-12-24T12:52Z started
- 2026-12-24T12:53Z Six evidence sets passed their manifest and offline replay checks. All seven generated disks were separate copies of the same sealed TEST image. Each matched its original test directory, reported stopped and had no open handle. The copies account for 38,537 MiB by file allocation, including shared blocks.
- 2026-12-24T12:53Z checked: Confirm each candidate belongs to a completed execution, is stopped, has no open handle, differs from the source image and is not needed to replay the result. Leave pending guests, shared artifacts, branches and worktrees alone.
- 2026-12-24T12:53Z Removed just the seven stopped trial disk copies. Available space rose by 875 MiB to 59,945 MiB. The sealed source remained unchanged. All six manifests and all six offline comparisons passed again.
- 2026-12-24T12:53Z checked: Measure reclaimed storage and repeat the offline verification without the temporary copies. Separate nominal disk allocation from observed free space.
- 2026-12-24T12:53Z done

## Result

Retiring seven stopped guest disks recovered 875 MiB. All retained evidence still verifies without them. The 38,537 MiB allocation included shared blocks.
