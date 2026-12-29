---
id: T2570
title: Repo org (D477): move desktop shell, lock, system helper, and internal tools out of kit/
status: queued
owner: t2570-prep
area: kit
created: 2026-12-29
updated: 2026-12-29T10:49Z
---

## Goal

The owner (2026-12-29): "Can we move apps and system outside of kit?" — approved the two-stage move plan so `kit/` matches the D477 `MIT OR Apache-2.0` boundary 1-to-1 with zero GPL subfolders inside `kit/`.

Run right after Build 70 lands and `kit-coordinator` completes its daily rotation, as two behaviour-preserving stages coordinated with `os-coordinator` (since `os/elements/`, CI workflows, and `settings-notices.toml` reference both paths):

- **Stage 1:** Move `kit/system/` to `desktop/system/`.
- **Stage 2:** Move `kit/apps/shell`, `kit/apps/shell-*`, and `kit/apps/lock` to `desktop/` (e.g. `desktop/shell/` or `desktop/apps/`), and move `kit/apps/tasks` and `kit/apps/website-shots` to `tools/`. Keep the permissive SDK tools/examples (`canvas`, `demo`, `template`, `prototypes`, `dev-strip`, `web-demo`) inside `kit/`.

Sequence `T2563` (D477 root/kit/desktop license flip) right behind these two stages so `kit/` needs no internal GPL carve-outs.

## Done when

- [ ] Stage 1: kit/system/ moved cleanly to desktop/system/ with all manifests, CI workflows, settings-notices.toml, and os/elements/ updated and green (behaviour unchanged)
- [ ] Stage 2: kit/apps/shell, kit/apps/shell-*, and kit/apps/lock moved to desktop/, and kit/apps/tasks and kit/apps/website-shots moved to tools/ (keeping SDK tools/examples canvas, demo, template, prototypes, dev-strip, web-demo in kit/), with all workspace/CI/os/elements paths green
- [ ] kit/ contains zero GPL-3.0-only desktop shell or system-helper folders, unblocking a clean D477 license flip in T2563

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
