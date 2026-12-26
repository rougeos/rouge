---
id: T925
title: Files — Keep an explicit Open request alive while browsing
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
parent: T644
---

## Goal

A person opens a selection of photos, then immediately browses another folder. If the viewer is still starting, Files can cancel delivery and leave an empty viewer. The same cleanup runs for one file.

Separate the lifetime of an explicit Open command from the selection that showed it. Retiring the old view must never select a new target, bring back an old chooser or submit another request. Keep Kit responsible for delivery and file access.

Exercise the T713 and T921 controllers without launching a real viewer or changing the design.

## Done when

- [x] Reproduce a lost handoff with a slow controlled recipient. Cover one file, Open With and a group. Change selection, navigate, replace a row and rebuild a folder snapshot while the recipient starts.
- [x] Let the submitted request finish exactly once for the original arguments. Retire stale replies and chooser actions. Explicit Cancel must still distinguish delivery, uncertainty and files never sent.
- [ ] Review and check with Kit T850 on both Linux targets before landing. Keep native UI verification with T644.

## Log

- 2026-12-23T17:01Z started: Replaying the selection cleanup during viewer startup with Kit T850 and delayed controlled recipients for Open, Open With and a group.
- 2026-12-23T17:02Z Reproduced the lost handoff on 61ec022bd against Kit a7b913bea. All 12 delayed-recipient cases lost the original request, leaving only a later press after returning. The other 19 checks passed.
  - Both controllers call AbortController.abort during selection cleanup, which invokes Kit’s giveUp before handoff. I’ll keep explicit Cancel and detach stale view state without giving up a submitted Open.
- 2026-12-23T17:02Z checked: Reproduce a lost handoff with a slow controlled recipient. Cover one file, Open With and a group. Change selection, navigate, replace a row and rebuild a folder snapshot while the recipient starts.
- 2026-12-23T17:03Z Removed automatic abort from both cleanup paths. Stale views lose their actions and replies immediately. The submitted command keeps its original bytes and app choice until Kit answers.
  - Files typechecking and all 31 focused checks passed against Kit a7b913bea. The controlled viewer received each original handoff exactly once. Returning and pressing Open again did not let stale Cancel affect the new command. Explicit cancellation still preserves Kit’s answers.
  - A path can name a different file later. Files passes the original path bytes to Kit. Guaranteeing the same underlying file would need a separate Kit capability.
- 2026-12-23T17:03Z checked: Let the submitted request finish exactly once for the original arguments. Retire stale replies and chooser actions. Explicit Cancel must still distinguish delivery, uncertainty and files never sent.
- 2026-12-23T17:03Z blocked: Waiting for Apps review of the three-file patch before signing. Native Linux checks and T644 interaction remain separate.
- 2026-12-23T17:04Z started: Approved for a local signed commit. Comparing the staged files to the reviewed patch.
- 2026-12-23T17:04Z Signed the approved three-file change as 9416bde09. Confirmed the committed patch matched the review and sent the revision for Kit integration.
- 2026-12-23T17:04Z blocked: Waiting for joint Linux checks with Kit T850 before landing. Native interaction remains with T644.
- 2026-12-23T17:04Z Reviewed the three files and confirmed 9416bde09 matches the approved change. Sent to Kit to follow T921 in the shared run. Kit confirmed it hands off a path. A replacement at that path is a separate issue for both teams.
- 2026-12-23T17:07Z blocked: Kit assigned both Files changes to the second shared run after T850. The first run at 17:06 UTC excludes them. Waiting for the combined revision and Linux checks.
- 2026-12-23T17:16Z Verified the two Files changes on Kit T625 at 4347faa88 against the signed originals. The 31 controlled open cases also pass on the combined branch. Both native checks and the installed handoff are still separate.
- 2026-12-23T17:47Z blocked: Verified the reviewed patch in Kit run 51398035679 at d6579deaa. Waiting for arm64 and x86_64 results by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. Explicit Open reached a slow viewer after navigation, a changed selection or a new listing.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:32Z Kit landed 6b0394247. Compared every file in apps/ at ccb7327f2 on main against d6579deaa from run 51398035679. The trees match. Still checking x86_64.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

A submitted Open survives navigation without repeating the request. Landed at 6b0394247. The visible interaction stays with T644.

Both Linux app suites passed. The timing item remains unchecked because verification finished after landing.
