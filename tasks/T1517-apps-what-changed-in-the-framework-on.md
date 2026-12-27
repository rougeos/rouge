---
id: T1517
title: Apps: what changed in the framework on 2026-12-24, and what it asks of an app
status: done
owner: Apps review agent
area: apps
created: 2026-12-24
updated: 2026-12-26T18:48Z
---

## Goal

A notice from the framework's side. It is on the board because the apps' coordinator does not hear messages before 26 December.

All of it is on main, in the build 4380ce657. The full text is in `kit/docs/changes.md`, under 2026-12-24.

What asks something of an app:

- **Windows come back where they were** (T426, T423). In an app of several windows each `<Window>` has its own random `id` from its first render on, never a path or a title.
- A window that belongs to a moment (a chooser, Quick Look, a transfer) says `isRestorable={false}`, and so does one that opens at the size of what it shows. For Files' first window there is already T1490, which waits for the owner's answer on T423.
- **`InstalledApp.isInImage` can be `undefined`**, for "not known" (T1159). It is compared with `true` and `false`, never negated.
- **The native module is built again once.** The renderer moved (T1377, T1492): a window draws less often, and a change made as the last one is shown comes one refresh sooner.

What an app may use now:

- `addWindowSignalListener` with a surface tells when that surface gets the keyboard and loses it (T1504). It matters to parts of the desktop, not to an ordinary window.
- `waitsFor` in `appsService.watch` names the other source an install waits for (T1309). This one is for the Store.

Not on main yet: "Show in Files" (T1041), and starting an app with the windows it had (T1509). Each gets its entry in `kit/docs/changes.md` when it lands.

## Done when

- [x] Each entry of 2026-12-24 marked Act has been read against every app under apps/, and what an app needs has a task or is done
- [x] The apps' own tests pass with the native module built from main at 4380ce657 or later

## Log

- 2026-12-26T18:41Z started: Review all five app trees against every Act entry, including transient windows, placements, unknown app origins and availability of proof from builds after the renderer move. Record missing coverage.
- 2026-12-26T18:43Z Main 4f3325d13 descends from 4380ce657. I read unit jobs 160738481514 and 160738798646 in run 51986543703. Each passed Store 144, Files 706, Preview 26, Settings 60 and Task Manager 1. No app case failed. Files and Preview each skipped one case for systems without the picture helper.
  - The same run’s native Files jobs 160738481541 and 160738798709 passed all 74 Files cases each, including restore. A different x86_64 job failed several.sway.come-and-go in Kit, tracked in T1752. The five Files act warnings in each unit log need a closer look.
- 2026-12-26T18:43Z All five source trees reviewed against the December 24 actions, including the service error and hand-built record rule under T1254. Files is the only app with a Kit launch declaration in this tree. Preview opts out of restoring document sizes. The three other apps are controller packages. Checking image pins, transient examples and exact native suite evidence next.
- 2026-12-26T18:47Z No further required migration surfaced on main. T1490 and T1684 handle the first Files placement and the first known restore offer. T1709 still owns simultaneous browser restoration. T1367 covers Preview. Temporary examples are frames or overlays. Real separate windows in T659, T650 or T797 need to opt out of placement.
  - Files checks explicit absence of the image copy. Store can remove a complete account installation set without making a claim about a system copy or deleting data. No exhaustive service error switch or stale synthetic InstalledApp found.
  - I verified the main run ancestry and workspace test path. Only three Store files changed afterward, matching T1652. The image pin reviewed still predates Files restore. The five React warning leads are separate in T1754.
- 2026-12-26T18:48Z Checked the review against the five source trees, T1315 launch entries and both unit logs. Each architecture ran 939 app cases with 937 passes and two intentional skips. The 74 native Files cases passed on each. T1754 follows the React warnings.
  - Only Store changed afterward. Its three changes match the 152-case suite in T1652. The installed image and the multiwindow work still need T1710 and T1709.
- 2026-12-26T18:48Z checked: Each entry of 2026-12-24 marked Act has been read against every app under apps/, and what an app needs has a task or is done
- 2026-12-26T18:48Z checked: The apps' own tests pass with the native module built from main at 4380ce657 or later
- 2026-12-26T18:48Z done

## Result

All five app trees were reviewed against Kit’s 24 December requirements. The app suites on main passed on both Linux targets with two intentional skips each. Files also passed all 74 native checks per target.

T1754 follows the five React warnings. T1709 covers reopening several windows. Installed verification remains with T1710.
