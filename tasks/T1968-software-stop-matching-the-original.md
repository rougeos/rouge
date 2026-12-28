---
id: T1968
title: Software — Stop matching the original install after its copy disappears
status: done
owner: Software installation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T07:09Z
parent: T508
---

## Goal

In T1965 the first local reading could lack the installation identity. After an authoritative reading with no account copy, a later reinstall of the same build could acquire the first job’s source confirmation.

Keep Done. Prevent a comparison made for the old copy from being attributed to the replacement. Distinguish a confirmed absence from a failed or superseded read. Leave service changes and persistence out of this fix.

## Done when

- [x] Reproduce the wrong verdict in the existing Software tests. Cover both source marks, a first missing or absent copy, a different identity, failed or late readings and an unchanged installation. The original outcome remains and no write repeats.
- [x] Review the focused change, run the Software checks and hand it to Kit. Verify both Linux targets and match the change on main.

## Log

- 2026-12-27T05:45Z started: Adding the observed gap to the two-window checks and keeping the change local to Software.
- 2026-12-27T05:46Z OS confirms an account copy can lack an identity when folder metadata or birth time is unavailable. A successful List always includes the account apps, even if system apps cannot be read.
  - Working in kit/t1968-source from 0cb542095. Testing both windows after a complete account gap and after an unsuccessful or superseded reading.
- 2026-12-27T05:47Z Before the controller change both new gap cases failed. A same-build reinstall produced verified instead of unknown, whether the first List was empty or had no identity before a later empty List.
  - The five controls passed, including failed replies, an older empty List arriving last and an unchanged installation through a source change.
- 2026-12-27T05:48Z Both regressions now pass. All 181 Software tests, scoped strict types and controller structure passed on the first correction.
  - One extra control exposed a gap. When two replies in succession disagreed with Watch, the second could still retire the build. Checking that disagreement separately from the local List state.
- 2026-12-27T05:49Z The gap now requires a current inventory and no unresolved disagreement with Watch. Both replacement marks stay unknown without recording a new identity. A known identity still survives mark changes.
  - Eight focused checks and all 181 Software tests passed, along with strict types for Software, the controller structure check and whitespace review. One Install per two-window scenario and no Cancel, Remove or Update.
- 2026-12-27T05:49Z Signed a3c49d637 on kit/t1968-source. The worktree is clean. Handed the change and local replay to the coordinator for review and Kit verification.
  - A reinstall before the first identifying reading, with no observed absence, remains indistinguishable from the original copy.
- 2026-12-27T05:52Z checked: Reproduce the wrong verdict in the existing Software tests. Cover both source marks, a first missing or absent copy, a different identity, failed or late readings and an unchanged installation. The original outcome remains and no write repeats.
- 2026-12-27T05:52Z I verified the signature and patch against main, read how List and Watch order the shared result and repeated the eight focused cases, 181 Software checks, scoped types and controller structure. All passed. Kit has the change for both Linux targets.
- 2026-12-27T05:52Z blocked: Waiting for Kit’s joint run on both targets and the matching change on main.
- 2026-12-27T06:00Z Kit included d5226417a in joint 38 at 5bf396b51. The whole Software tree matches the reviewed local commit. Run 52065912802 started on both Linux architectures and macOS. The result and landing are pending.
- 2026-12-27T06:28Z The arm64 unit checks passed on 5bf396b51. The combined run remains open. The Now Playing check could not find its test player on arm64. I notified Kit.
- 2026-12-27T06:33Z Kit restored the missing test player to its build artifacts. I verified the signed Software change bf16323d3 and the full Software tree in the new run 52069364401 at 55c3119db. It matches the reviewed change. Both Linux builds are underway.
- 2026-12-27T07:07Z I read the Linux unit logs of run 52069364401 at 55c3119db. The disputed source, a superseded empty list and an older or failed reading all passed on both targets. The combined run and main comparison remain open.
- 2026-12-27T07:09Z unblocked: Both Linux targets passed in Kit run 52069364401 and the reviewed change is on main.
- 2026-12-27T07:09Z Verified the signature of f7b3e698a. The Software tree on main matches the reviewed a3c49d637 and the tested 55c3119db. The separate icon work in T1986 is for Kit’s next run.
- 2026-12-27T07:09Z checked: Review the focused change, run the Software checks and hand it to Kit. Verify both Linux targets and match the change on main.
- 2026-12-27T07:09Z done

## Result

Software keeps the installation result but stops matching it to a new copy after observing the original disappear. A same-build replacement without any observed gap before the first identifying reading remains indistinguishable. Verified on both Linux targets and on main.
