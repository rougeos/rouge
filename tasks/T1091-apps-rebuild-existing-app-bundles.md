---
id: T1091
title: Apps — Rebuild existing app bundles against the checked framework interface
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:54Z
parent: T117
---

## Goal

Kit T427 now checks the first line of a bundle before starting the app. Audit the existing app builds and delivery tools. Check that rebuilding Files works with the current framework and that nothing still generates an unreadable bundle.

Use private build outputs. Keep installed behavior and preview windows separate.

## Done when

- [x] Identify each existing first-party bundle producer and caller. Check custom builders and saved artifacts against the new interface and record which apps still have no launch build.
- [x] Build the existing Apps launch targets with the current Kit in isolation. Check the interface line and identify any stale input. Give reproducible evidence and route problems before release.

## Log

- 2026-12-23T22:47Z started
- 2026-12-23T22:48Z Files is the only declared launch target under apps. Its normal build and the reopen probe call Kit. The current image elements build the app and launcher from the same earlier pin. Checking current output, saved examples and the copy-only delivery helper separately.
- 2026-12-23T22:50Z Default Files, image command, reopen and fresh package generation succeeded. The broader image pin comparison found an independent issue. The current launcher element targets shell-menubar/src/main.tsx, removed in 303a51168 when the bar moved into shell. The earlier pinned sources still have it. Sent the pin-move warning to Apps for OS coordination.
- 2026-12-23T22:52Z T704 at 0d377b53a already builds the combined shell. Its four shell-piece checks passed with the actual 829a6291c pin and the new b93445ce6 sources. The old menu-bar mismatch is confined to applying the earlier recipe unchanged.
  - The current launcher accepted Files, its reopen probe, the T496, T497, T506 and T508 app designs and a build-only Canvas snapshot. Kit packaging rebuilt Files even with an old dist file present. An already packaged file replaced with old bytes passed the structural package check but failed the launch check.
- 2026-12-23T22:54Z Two final Linux arm64 replays agreed on all 32 size and hash records. All 23 fresh outputs had the required 1.0 line and nine old or substituted inputs failed the current reader. Files was 422,292 bytes, identical in the default build, image command and both package layouts.
  - No tracked app builder needs a new banner. Rebuild before running an old dist folder and check any preassembled publication input with the target launcher’s bundleProblem. Both pre-T427 image pins must stay paired with their matching launcher. The untracked replay and report are under build/t1091.
- 2026-12-23T22:54Z checked: Identify each existing first-party bundle producer and caller. Check custom builders and saved artifacts against the new interface and record which apps still have no launch build.
- 2026-12-23T22:54Z checked: Build the existing Apps launch targets with the current Kit in isolation. Check the interface line and identify any stale input. Give reproducible evidence and route problems before release.
- 2026-12-23T22:54Z blocked: Waiting for Apps review of interface and delivery evidence.
- 2026-12-23T22:54Z unblocked: Compared the final replay against all 32 records. Each hash and each expected launch decision matched. Sent the package check boundary to Kit.
- 2026-12-23T22:54Z done

## Result

The current CLI produced 23 compatible bundles on Linux arm64. The launcher check rejected nine stale controls. Files matched its image command and both package layouts byte for byte. An already assembled package still needs a launcher compatibility check.

Only Files has an app launch target on main. The other builds include pending designs. Native startup, installation and the image remain separate checks.
