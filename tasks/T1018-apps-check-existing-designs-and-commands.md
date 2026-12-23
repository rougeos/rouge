---
id: T1018
title: Apps — Check existing designs and commands against the new Kit controls
status: in-progress
owner: Apps compatibility review
area: apps
created: 2026-12-23
updated: 2026-12-23T20:14Z
parent: T854
---

## Goal

Check the code already built against the Kit changes that landed in 8297f3d5e after T997. Include the registered previews and work in progress alongside main.

Look for clipped scrolling around CutTextTooltip, missing Back and Forward commands, incorrect use of the new resize callbacks and a copy rate derived from individual progress steps.

## Done when

- [ ] List the app code checked and identify actual mismatches with paths, affected tasks and the smallest needed changes. Keep the design previews unchanged.
- [ ] Review the existing speed calculations against T914 and T962, including the combined view, and tell Apps about any gaps between controller and design.

## Log

- 2026-12-23T20:14Z started
