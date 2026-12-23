---
id: T559
title: Verify offline Files build and document its image requirements
status: done
owner: Files delivery agent
area: apps
created: 2026-12-22
updated: 2026-12-23T06:11Z
parent: T117
---

## Goal

Prepare the Files inputs for the development image, using the landed app and the existing lock. T299 and T519 cover the image and activation.

Keep build and runtime requirements in the app folder so Kit and OS can check the next pin. Distinguish the landed entry from the later windowless version in T552.

## Done when

- [x] Build the installable directory from the prepared workspace with no network, verify its contents and compare the external dependencies against the parent of the Files merge.
- [x] Record data and licensing, runtime files, services and bus use in apps/files. Check the handoff with Kit and OS.

## Log

- 2026-12-22T18:07Z started
- 2026-12-22T18:07Z The image agent confirmed the 127 outside packages are unchanged. OS confirms Files goes straight into the image under D203. T515 is for Flatpak apps and does not block Files.
  - Identified a possible next-pin failure. The Settings test folder has no package manifest. Verify whether the image workspace resolver sees that directory and check the full workspace, beyond the npm lock.
- 2026-12-22T18:07Z Confirmed the two lock additions at 02a85204 are apps/files and its workspace link. All prior entries match exactly, including 127 outside packages. The image resolver fails on the clean checkout. It finds apps/files and apps/settings and exits with “workspace apps/settings: no package.json”. The test-only Settings tree needs its own workspace declaration or a resolver change.
- 2026-12-22T18:08Z Reproduced the resolver error independently on 02a85204. The image resolver requires a manifest in every apps directory. The Kit lock checker skips a directory without one. Fix the workspace with a private Settings manifest and the matching local lock entries. No production Settings entry or new dependency.
- 2026-12-22T18:09Z Added the private Settings workspace and regenerated the lock offline using npm. Only the two local Settings entries changed. The image resolver now links all 21 workspaces with the eight image build tool packages. Fresh offline npm ci, Kit lock-check, Settings host and child builds and all 11 provider tests passed.
- 2026-12-22T18:09Z Verified 910ace92 on a fresh archive with both the image resolver and the Kit lock checker. All 21 local workspaces linked. The lock delta contains only the Settings package and its link. The isolated Linux build used eight tool packages. Confirmed the same installable bundle before and after the manifest change.
  - Kit agreed to test the fix with the T257 workflow check that runs the image resolver, and to land both together if green. The OS pin after 3f948386 will use a revision with the fix.
- 2026-12-22T18:09Z Signed 910ace92 adds the Settings manifest and its two local lock entries. Signed f876c1c0 documents the Files handoff in a separate commit. Tested the exact README command in a network-disabled Linux namespace with the image resolver, seven locked JS packages and the parser. Used the locked local tools for esbuild and parser binaries, not a BuildStream build.
  - The install tree contains only package.json (897 bytes) and dist/app.mjs (328,079 bytes), both mode 0644. The bundle is byte-identical to the clean 02a85204 run. Verified syntax, app id, and the folder contents. No push or image integration.
- 2026-12-22T18:09Z checked: Build the installable directory from the prepared workspace with no network, verify its contents and compare the external dependencies against the parent of the Files merge.
- 2026-12-22T18:09Z checked: Record data and licensing, runtime files, services and bus use in apps/files. Check the handoff with Kit and OS.
- 2026-12-22T18:10Z Reviewed the manifest, lock, installation instructions, runtime paths and both signatures. Pushed f876c1c0 to kit/t559-files-image for Kit and OS. Kit will include it with the T257 regression check. If that check is not ready by 19:09 UTC, Kit and Apps agreed to verify the fix separately.
  - The offline test used locked local build tools. It did not build or boot a new OS image.
- 2026-12-22T18:10Z blocked: Waiting for the combined T257 Kit workflow and landing on main.
- 2026-12-22T18:17Z At 18:17 UTC the image agent had seven waiting messages and no active listener. Notified Kit so it can resume the shared check. The signed branch is already available to both coordinators.
- 2026-12-22T18:18Z Kit reassigned the resolver check at 18:18 UTC to an available agent. The guard branch starts at the reviewed fix f876c1c0. The deadline for independent verification remains 19:09 UTC.
- 2026-12-22T18:26Z Reconciled the two counts for Kit. There are 127 external lock paths, 125 distinct names and 126 distinct tarball URLs. Both nested copies of @oxc-project/types are version 0.161.0. The root copy is 0.163.0. None of these changed.
- 2026-12-22T18:27Z Verified the signed fix f876c1c0 is included in Kit guard run 51135823742 on 97f60cb7. No separate run needed. Kit owns the review and landing.
- 2026-12-22T18:34Z Kit combined four changes in run 51137026675 at b8032ccc after measuring eight workflows waiting for capacity. It supersedes the cancelled 51135823742.
  - Verified both f876c1c0 and the guard 97f60cb7 are included. The app folders and lock have no further differences. Kit owns review and landing. Recheck at 19:09 UTC if still waiting.
- 2026-12-22T19:09Z unblocked: Kit landed the image resolver check and the reviewed Apps changes together in ecfa615d0.
- 2026-12-22T19:09Z Read run 51137026675 at b8032ccc. All 19 jobs that ran passed, including both Linux architectures and macOS. The three Apps paths on main match f876c1c0 byte for byte.
  - Rechecked main b6e85e445 on a fresh archive. The lock checker and the image resolver linked all 21 workspaces. The only lock difference is the Settings workspace and its link.
- 2026-12-22T19:09Z done
- 2026-12-23T06:11Z Verified the development image now uses the Files element. The prototype line in the Apps README is stale. Correcting the instructions for the development strip.
  - Reviewed the build inventory for OS. The retained Linux launch and light and dark appearance checks are separate from generated build outputs.

## Result

Verified the offline Files build, documented the installable files and fixed the missing Settings workspace manifest. Kit landed the changes with its regression check at ecfa615d0. The image resolver and lock check both pass on main.
The offline build used locked local tools. OS image and boot checks belong to T299 and T519. T562 updates the handoff for Files activation.
