---
id: T2736
title: Web engine Step 4: baseline Chromium Stable Linux builds (x86_64 + arm64) on 32-core GitHub runner
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:39Z
parent: T1656
---

## Goal

Owner green-lit Step 4 of kit/docs/proposals/web-view-engine.md (2026-12-29): start from-source Chromium builds for Linux only (x86_64 and cross-compiled arm64) on a GitHub 32-core Linux x64 larger runner (128 GB RAM, 1 TB SSD, Stable channel). Never build Chromium on the owner's Mac.

Prepare Step 4 cleanly on a work branch (workflow_dispatch only, triggered manually on trusted branches only, never on fork PRs):
- Pin the current Chromium Stable source release + depot_tools/toolchain inputs.
- Build stock Chromium for Linux x86_64 and cross-compiled Linux arm64 on the 32-core runner (runner label TBD from owner).
- Measure: (1) full build time & per-minute cost for x86_64 and arm64, (2) bit-for-bit reproducibility across two builds, and (3) incremental rebuild/relink time after a 1-line C++ change.
- Keep everything ready to run the moment the owner confirms the 32-core GitHub runner label; do NOT trigger paid larger-runner jobs until the label is confirmed and cost guardrails (timeout-minutes, concurrency=1/2) are set.

## Done when

- [ ] Manual workflow_dispatch Chromium Step 4 build workflow and scripts are ready and reviewed (strictly never runs on the owner's Mac or untrusted fork PRs)
- [ ] Stock Chromium Stable builds cleanly for Linux x86_64 and cross-compiled Linux arm64 on the 32-core GitHub runner
- [ ] Measured and logged: build time, dollar cost, bit-for-bit reproducibility across two builds, and 1-line patch incremental rebuild time

## Log

- 2026-12-30T06:24Z started
- 2026-12-30T06:39Z Branch kit/t2736-chromium-build at 68afeafe: tools/chromium (pins, one script per stage) and the hand-started workflow. The release's full archive holds every input but the arm64 sysroot (checked on a free runner, run 52694718198).
  - Now trying on free runners, run 52696377040: the guards, gn gen for both targets, a small official target (d8) built twice with no network and compared.
  - No paid run has been started.
