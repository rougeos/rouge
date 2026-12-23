---
id: T880
title: Task Manager — Follow running apps through a restart or exit
status: done
owner: t880-running-apps
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T506
---

## Goal

Use Kit T788 to read the current account’s running apps. When T613 supplies names, match them by desktop ID. Keep each measurement independent of the others and remove a row when its app exits.

Reuse the T506 trial. Keep generated data with the sample. Use no process controls or second registry reader. The design stays in T506 and the image check in T853.

## Done when

- [x] Replay a known app, two instances, an exit and a restart using generated data with the real Kit reader. Check missing CPU, memory and name information, idle zero and a failed service.
- [x] Verify the controller against the shared Kit interfaces and on both Linux targets. Keep the current preview unchanged. Report what the installed check still needs.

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
- 2026-12-23T16:02Z The two-file direct names patch applied to the Task Manager sources in joint-j2. It passed the generated running-app replay and the targeted typecheck with T506’s components and fakes. The same public names map worked on T869 after changing the helper fixture from a names object to the apps array.
  - No new dependency for names. Icons require the additional public components hook. Preparing the independent picture check with a controlled reader.
- 2026-12-23T16:03Z The public useAppIcons trial used the T506 column callback, desktop ID key and sort function with generated snapshots only. Two running apps with the same label kept distinct picture objects across 20 CPU order changes and 20 fresh name maps. Only the two initial reads started.
  - Missing and failed pictures kept the generic icon. An installed but idle app was never requested. Replies after exit, replacement and names-service loss did not repopulate a row. The app, native renderer, actual files and decoder were not run.
- 2026-12-23T16:07Z The public AppNames fixture replays unchanged on both Kit revisions. The combined trial passed three strict type checks and six generated replays.
  - Preparing the reviewed two-file names patch on kit/t880-files-names from 1fb2b3752. T506 calls useRunningApps() without arguments and all five fakes take no labels. The icon experiment stays separate.
- 2026-12-23T16:08Z Signed c48ff6bee on local kit/t880-files-names from 1fb2b3752. Only the controller and its public-source replay changed. Verified the SSH signature and a clean worktree.
  - Strict type checks passed for the branch and with T506’s planned components and fakes. The branch replay passed with generated session units and a controlled names source.
  - No push or changes to the existing CI hold. This names change needs the next joint check. The icon experiment remains separate and T853 still covers the installed account.
- 2026-12-23T16:10Z Verified signed c48ff6bee and its two-file diff. Sent the controller and test to Kit for the next joint run. The current run at 1fb2b3752 covers the earlier controller only.
- 2026-12-23T16:10Z Replaying the isolated icon trial against Kit’s published 293ddedbb and checking the prerequisites for a generated real decode in the hosted environment. The names branch and current Linux wait stay unchanged.
- 2026-12-23T16:10Z Kit packages at 293ddedbb match the earlier trial tree exactly. The isolated T506 type check and both generated replays passed unchanged.
  - The normal hosted Kit box is Fedora and lacks the base picture helper. The public path requires that program at its fixed location outside Flatpak. Preparing a generated no-window probe for an environment that supplies it.
- 2026-12-23T16:12Z Prepared a standalone generated SVG trial using the public icon hook, actual file and picture readers and no app session or window. The Mac run checked the missing-ID case then reported Linux required with exit 77.
  - The next real decode needs a matching native addon and the base helper together in a Linux TEST or dev image. No hosted job, image run or actual decode was performed. The reviewed names change remains separate.
- 2026-12-23T16:14Z OS accepted an isolated probe of the real picture helper at the next compatible lab slot after the desktop update. Preparing the matching x86_64 native module for the generated SVG test. This remains separate from the T853 account checks.
- 2026-12-23T16:16Z Verified the x86_64 module from Kit 3a229d2d5, run 51368569000. Its native sources match T869 at 293ddedbb. The separate system helper differs and is unused in this exercise. Sent the checksums and generated icon probe to OS. Three lab runs are planned after the desktop update.
- 2026-12-23T16:18Z OS ran the probe on dev image 1.20261223.3786 as an ordinary user. Three passes with 3a229d2d5 and the real helper. Each produced 16 × 16 held pixels, kept the picture through reordering and dropped the row on exit.
  - The original image module at 96c357391 lacks a required call and returned 77. OS will repeat with the new image module. These are generated icons. T853 still needs a real window and account.
- 2026-12-23T16:30Z blocked: Kit 51375569159 passed the Apps suites on arm64. A Quick Look failure in Kit prevented x86_64. Waiting for both targets in 51380399829 at 2b074cd70 with the T102 fix. Check by 17:28 UTC.
- 2026-12-23T16:30Z Confirmed that the Task Manager source and tests match c48ff6bee in 2b074cd70.
- 2026-12-23T16:54Z blocked: On main in cb580b494. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Verify the controller against the shared Kit interfaces and on both Linux targets. Keep the current preview unchanged. Report what the installed check still needs.
- 2026-12-23T17:23Z done

## Result

Task Manager at cb580b494 kept readings with the correct instance through delayed names, restarts and exits.

The independent system monitor delay is in T937. The installed window and account check are still in T853.
