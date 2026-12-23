---
id: T880
title: Task Manager — Follow running apps through a restart or exit
status: in-progress
owner: t880-running-apps
area: apps
created: 2026-12-23
updated: 2026-12-23T16:01Z
blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
parent: T506
---

## Goal

Use Kit T788 to read the current account’s running apps. When T613 supplies names, match them by desktop ID. Keep each measurement independent of the others and remove a row when its app exits.

Reuse the T506 trial. Keep generated data with the sample. Use no process controls or second registry reader. The design stays in T506 and the image check in T853.

## Done when

- [x] Replay a known app, two instances, an exit and a restart using generated data with the real Kit reader. Check missing CPU, memory and name information, idle zero and a failed service.
- [ ] Verify the controller against the shared Kit interfaces and on both Linux targets. Keep the current preview unchanged. Report what the installed check still needs.

## Log

- 2026-12-23T15:17Z started: Replaying generated running app measurements through the Kit reader on a separate branch. The T506 sample and T853 image check stay separate.
- 2026-12-23T15:18Z The T506 trial suppressed all readings when names were pending, and dropped running IDs missing from the installed list. The Kit reader already handles unit grouping, CPU baselines and memory totals.
  - Use its rows directly. Match optional names and icons by desktop ID, retaining the ID and a generic icon when no name or icon is ready. T613 has no installed list interface on main yet.
- 2026-12-23T15:20Z The hook passes a scoped type check on its own and against the T506 table, sample and fakes in a separate copy. The generated replay with the actual Kit reader shows the sum of two instances, a surviving instance, an exit and a restart with no initial CPU baseline.
  - The first test bundle had a duplicate import name. Aliasing it as in Files resolved that. The existing renderer warned about its deprecation. Sent the coordinator a proposed test workspace and its two lock entries.
- 2026-12-23T15:21Z checked: Replay a known app, two instances, an exit and a restart using generated data with the real Kit reader. Check missing CPU, memory and name information, idle zero and a failed service.
- 2026-12-23T15:21Z The approved workspace is discoverable by the Kit unit job. Its lock check passed for all 26 packages. All existing lock entries compare equal. Only the new local workspace and its link were added.
  - The targeted npm workspace test passed, including a busy interval, zero, missing readings and loss of the service. The worker had only a generated folder. Strict TypeScript passed for the hook alone and in a separate copy of T506.
- 2026-12-23T15:21Z Signed local ab77d2e62 on kit/t880-running-apps. The T506 preview and its registration are unchanged. No push or CI.
  - The shared Linux checks on both architectures are still pending. In the image, T853 must compare readings for an installed app and a desktop app with their session counters, check exit and account isolation. Wire the shared name source into the optional input once available.
- 2026-12-23T15:25Z Reviewed the generated session replay and signed ab77d2e62. The app stays visible by desktop ID if its label is late or missing. Changing the label keeps the current readings intact. Published the branch for Kit’s next shared check.
- 2026-12-23T15:25Z blocked: Waiting for both Linux jobs with ab77d2e62. The installed account and desktop check remains in T853.
- 2026-12-23T15:30Z Kit confirmed ab77d2e62 for the next shared run after the renderer update. It merges with both Store lock entries from T885.
- 2026-12-23T15:31Z Checking the T613 names map separately under build without modifying the queued branch. Both names and running use the same internal family, which currently has only one helper slot. Checking that both sources start, in either order, with generated events only.
- 2026-12-23T15:33Z The original T613 and T817 exports collide at InstalledApps, and there are two declarations of apps. In the first combined version, only the first of names and running starts.
  - With the T613 correction 37e230a27 and T817 47802e2d8 in scratch, both orders now deliver both values with one start and stop per source. Strict types passed. Helper launch and running observations were replaced with generated events.
- 2026-12-23T15:34Z Reproduced a conflict between the running app reader and the app names helper. The second source never started. On Kit’s correction 37e230a27 with 47802e2d8, both orders give both values with one start and one stop per source. The controller on the shared run still gets optional labels separately.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T15:34Z The scratch controller reads apps.names and looks up each running ID directly in Kit’s map. The T613 source currently gives names only, so the generic icon stays until T869.
  - The generated test shows two IDs with the same name, both renamed separately, missing labels, unavailable names and a late label after exit. One running subscription remained. The combined seven checks for Task Manager and Store passed. Strict types also passed with the T506 components and fakes.
  - The proposed two-file patch reapplies to a copy of ab77d2e62. No changes to the queued worktree, preview or waiting condition.
- 2026-12-23T16:00Z Independent scratch trial with joint Kit 1fb2b3752 and local T869 b08516a0a. Rechecking the direct names dependency alone, then generated pictures for the running IDs through the public hook.
  - The shared CI hold, registered Task Manager design and owner review remain unchanged.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
