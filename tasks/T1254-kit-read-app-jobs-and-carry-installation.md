---
id: T1254
title: Kit — Read app jobs and carry installation identities for Store and Settings
status: done
owner: t1254-app-jobs
area: kit
created: 2026-12-24
updated: 2026-12-24T08:49Z
parent: T851
---

## Goal

The T516 service on base/apps-install (9b99af1b5, os/docs/apps-service.md) now describes the second half of the calls. Kit’s T817 surface still exposes List, Look, Access and Refresh only. Store T851 and Settings T852 need the rest to replace their simulated jobs and settings. Files T771 also needs the complete installation set.

For example, a stable and a beta installation share one app ID. List currently drops both the active installation identifier and the other branches. Remove needs them all, including after a reinstall. A Watch can report a completed job before the initiating call returns.

## Done when

- [x] Coordinate the public types and timing with OS and Apps. Preserve missing coverage, installation IDs, other branches and open builds. An older response cannot assert that there are no other branches.
- [x] Support Watch snapshots, job actions and the saved update switch through the existing Kit service interface. Include changed installations, an interrupted answer, cancellation, a background job returning to waiting and an unknown switch value. Keep app-data erasure separate.
- [x] Check the actual service examples and prior readers on both Linux targets. Give Apps the revisions for early integration. Keep the signed Store connection and service delivery with OS.

## Log

- 2026-12-24T05:36Z assigned: t1254-app-jobs
- 2026-12-24T05:36Z Given to a new agent of Kit. It starts from base/apps-install 9b99af1b5, which holds the service's interface file, and changes only kit/packages/system. It lands after the service does.
  - The first piece, sent to Apps on its own for an early trial: an app's installation, its other branches and its open builds, each with a word for "not known" that an older service's answer gets.
- 2026-12-24T05:36Z started
- 2026-12-24T05:38Z Part 1 is on kit/t1254-app-jobs at e62bb126e: builtAt, installedAt, installation, otherBranches, openBuilds, needsRestart and installationsOf. appsService tests 15 of 16; the 16th needs part 2's methods. Three faults put back and seen red. Coordinators told.
- 2026-12-24T05:41Z Part 2 pushed: watch, install, update, updateAll, remove, cancel, setUpdates and the new errors. Plain Node on the Mac: package 105 pass, 6 skipped, 0 fail. Real service not run: it needs root, Flatpak and our patched library, over an hour; its recorded answers are the fixtures. Hosted jobs gh-51519807389 (arm64) and gh-51519814392 (x86_64) started.
- 2026-12-24T05:45Z Ready for review: kit/t1254-app-jobs at 58dc1475c. Hosted gh-51520088800 (arm64) and gh-51520096259 (x86_64): 111 tests, 109 pass, 0 fail, 2 skipped, typecheck passed. Lands after the service's own work. The real service was not run; its recorded answers are read.
- 2026-12-24T05:45Z checked: Coordinate the public types and timing with OS and Apps. Preserve missing coverage, installation IDs, other branches and open builds. An older response cannot assert that there are no other branches.
- 2026-12-24T05:45Z checked: Support Watch snapshots, job actions and the saved update switch through the existing Kit service interface. Include changed installations, an interrupted answer, cancellation, a background job returning to waiting and an unknown switch value. Keep app-data erasure separate.
- 2026-12-24T05:45Z checked: Check the actual service examples and prior readers on both Linux targets. Give Apps the revisions for early integration. Keep the signed Store connection and service delivery with OS.
- 2026-12-24T05:47Z Handed in at 58dc1475c: the reader, the jobs, the switch and the errors; 109 of 111 tests pass on both processors (2 skipped), types clean. The coordinator reads it next. It lands after the service (T516).
- 2026-12-24T05:47Z Read whole and accepted by the coordinator at 58dc1475c. One change when it goes into the tree: a job of UpdateAll reads as kind `updateAll`, as the method is called, not the wire's `update_all`. It waits for the service (T516) to be on main.
- 2026-12-24T07:32Z blocked: Waits for the apps service (T516) on main; the code is ready at 58dc1475c and goes in right after it.
- 2026-12-24T08:07Z unblocked
- 2026-12-24T08:07Z In the ninth build's tree (5710bff08), on top of the service that is on main now. The contract is the one it was written against.
  - Added as it went in: the kind of a job for all updates reads updateAll, as its method; the docs say that Offline, SourceDown and BadSignature can be about another source than the app's own, so no source is named with them.
  - The 13 commits of Apps that waited for it follow it in the same tree. Not proven yet: against the real service in an image.
- 2026-12-24T08:49Z done

## Result

On main in 2f6bb2cc8: an app can install, update and remove apps through the system's service, follow the jobs and set the switch for updates; kit run 51544126181 (arm64 and macOS) and desktop run 51544130785 (both processors), read job by job. Not tried yet against the real service in an image: that is with the pin that brings it.
