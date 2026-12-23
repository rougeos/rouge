---
id: T880
title: Task Manager — Follow running apps through a restart or exit
status: in-progress
owner: t880-running-apps
area: apps
created: 2026-12-23
updated: 2026-12-23T15:25Z
blocked: Waiting for both Linux jobs with ab77d2e62. The installed account and desktop check remains in T853.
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
