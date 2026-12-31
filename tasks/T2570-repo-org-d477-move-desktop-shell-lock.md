---
id: T2570
title: Repo org (D477): move desktop shell, lock, system helper, and internal tools out of kit/
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T18:29Z
---

## Goal

The owner (2026-12-29): "Can we move apps and system outside of kit?" — approved the two-stage move plan so `kit/` matches the D477 `MIT OR Apache-2.0` boundary 1-to-1 with zero GPL subfolders inside `kit/`.

Run right after Build 70 lands and `kit-coordinator` completes its daily rotation, as two behaviour-preserving stages coordinated with `os-coordinator` (since `os/elements/`, CI workflows, and `settings-notices.toml` reference both paths):

- **Stage 1:** Move `kit/system/` to `desktop/system/`.
- **Stage 2:** Move `kit/apps/shell`, `kit/apps/shell-*`, and `kit/apps/lock` to `desktop/` (e.g. `desktop/shell/` or `desktop/apps/`), and move `kit/apps/tasks` and `kit/apps/website-shots` to `tools/`. Keep the permissive SDK tools/examples (`canvas`, `demo`, `template`, `prototypes`, `dev-strip`, `web-demo`) inside `kit/`.

Sequence `T2563` (D477 root/kit/desktop license flip) right behind these two stages so `kit/` needs no internal GPL carve-outs.

## Done when

- [x] Stage 1: kit/system/ moved cleanly to desktop/system/ with all manifests, CI workflows, settings-notices.toml, and os/elements/ updated and green (behaviour unchanged)
- [x] Stage 2: kit/apps/shell, kit/apps/shell-*, and kit/apps/lock moved to desktop/, and kit/apps/tasks and kit/apps/website-shots moved to tools/ (keeping SDK tools/examples canvas, demo, template, prototypes, dev-strip, web-demo in kit/), with all workspace/CI/os/elements paths green
- [x] kit/ contains zero GPL-3.0-only desktop shell or system-helper folders, unblocking a clean D477 license flip in T2563

## Log

- 2026-12-29T08:56Z assigned: kit-coordinator
- 2026-12-29T08:56Z How it is done with the base (os-coordinator, 2026-12-29):
  - The 26th image pins the 70th build's landing commit, from before the move.
  - Both stages come in one pin. Each stage is a commit of moves alone, so that the trees can be compared; what must follow (paths in manifests, workflows and checks) is a commit of its own.
  - os/ stays as it is in these commits. The base's half, about 30 files, follows on a branch of os-coordinator's.
  - The pieces that are ready for the 71st build go in before the move.
- 2026-12-29T09:03Z Branding checked the website paths for Stage 2. Please update web/scripts/generate-shots.mjs in the path change commit. Line 39 builds the path from separate strings and a search for the full path will miss it.
  - Both macOS and Linux use entriesDir. Keep the canvas paths under kit/ and the output under build/website-shots.
  - Update the comment at line 2 and the Tasks and screenshot locations in specs/39-website.md (lines 68, 84, 128 and 129). The component package currently sits beside demo and prototypes. That description also changes with the move.
- 2026-12-29T09:12Z One folder more for stage 2: kit/apps/installer (T2445), which comes with the 71st build. It ships in our image only.
- 2026-12-29T10:36Z assigned: t2570-prep
- 2026-12-29T10:49Z t2570-prep: move and rewrite scripts for stage 1 written (102 files, all pure renames; 91 files of paths, no old path left outside os/, tasks/, decisions/, reports/). Running the Mac checks on the unmoved tree as a baseline, then stage 1 and stage 2.
- 2026-12-29T11:41Z t2570-prep: trial on the old base is done. Stage 1: 102 pure renames, checks on the Mac equal to the unmoved tree. Stage 2: 597 pure renames, 271 files of paths, checks equal (one dock test is flaky: it failed on the unmoved tree and passed moved). Now running the same scripts on origin/main as local signed commits, as kit-coordinator asked. Finding for T2563: kit/apps/canvas imports from the Tasks app and several shell programs.
- 2026-12-29T12:01Z t2570-prep: second run on origin/main (8aca5c0fe8) done. Local branches kit/t2570-stage1 (2 signed commits) and kit/t2570-stage2 (4 in all), not pushed; moves are pure renames (102 and 598); no old path left outside os/, tasks/, decisions/, reports/; Mac checks green, no native or image build run. Files: build/worktrees/t2570-prep/build/t2570/ (moves.md, paths.md, risks.md, scripts).
- 2026-12-29T12:03Z Prepared and read by the coordinator: 700 files move as pure renames in two commits, the paths follow in two others. One wrong replacement was found, in a comment, and put right.
  - Its whole runs start now, on both processors and on macOS (kit/t2570-stage2). It lands alone, before the 72nd build. The base's coordinator has the 79 lines of its own that name an old folder.
  - Open for the license change (T2563): the canvas and the prototypes, which are in the framework's folder, show the desktop's programs and so import code that is to be GPL.
- 2026-12-29T12:03Z assigned: kit-coordinator
- 2026-12-29T13:00Z Landed on main: 7db8f5c595, both stages with image 25 merged in.
  - The framework's checks on arm64 were green with the same number of tests in every job as main's last whole run; the desktop's were green on both processors.
  - The first run showed one thing the move had missed: paths that tests put together from pieces. Repaired, and each test's imports compared with the tree before the move.
  - The base's own references (os/) follow with its next pin.
  - Main's whole run (52525813959, 52525813928) is waited for before this is closed.
- 2026-12-29T13:00Z started
- 2026-12-29T13:25Z Base's half committed locally with the desktop's pin at 7db8f5c595: checks and resolve pass on both processors; the image build is left to the workflow.
- 2026-12-29T13:26Z The base's half is in the twenty-eighth joint branch: every element is built from the new folders. The first image build with them is the test.
- 2026-12-29T13:53Z Main's runs of the move are read: the desktop and the Mac module green; the framework 36 parts green.
  - One part red, the check of an app's menus bound again: not the move's, it was red before it too (T2620).
  - One part, the debug check, was cancelled at the end and says nothing; the 72nd's run has it.
  - Left: the base's own elements name the new folders with image 28.
- 2026-12-29T13:53Z checked: kit/ contains zero GPL-3.0-only desktop shell or system-helper folders, unblocking a clean D477 license flip in T2563
- 2026-12-29T18:29Z checked: Stage 1: kit/system/ moved cleanly to desktop/system/ with all manifests, CI workflows, settings-notices.toml, and os/elements/ updated and green (behaviour unchanged)
- 2026-12-29T18:29Z checked: Stage 2: kit/apps/shell, kit/apps/shell-*, and kit/apps/lock moved to desktop/, and kit/apps/tasks and kit/apps/website-shots moved to tools/ (keeping SDK tools/examples canvas, demo, template, prototypes, dev-strip, web-demo in kit/), with all workspace/CI/os/elements paths green
- 2026-12-29T18:29Z done

## Result

The desktop's folders are under desktop/ and the tools under tools/ on main, and the old folders are gone there.
Image 28 builds every element from the new folders on both processors, as the base system's coordinator reports.
