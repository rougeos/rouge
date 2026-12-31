---
id: T2843
title: Apps — Keep Open Preview from compiling the renderer on the Mac
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T01:55Z
---

## Goal

Opening a design in Tasks should show the preview without compiling the renderer on the Mac. Kit reported a local build that used 29 GB while opening an older design. Check the current Apps previews before another opening triggers one.

## Done when

- [ ] Compare the open Apps previews with the native modules available to Open Preview. Identify any missing inputs and count the distinct builds needed.
- [ ] Provide matching modules for the uncovered previews. Check resolution without launching a preview or building the renderer on the Mac.

## Log

- 2026-12-31T01:55Z started: Kit flagged 19 Apps previews on local branches. Compare their native inputs with the modules the launcher can actually reuse before ordering any builds.
