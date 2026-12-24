---
id: T1417
title: Preview — Build the viewer from its own app folder for an image trial
status: queued
owner: Preview delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:28Z
parent: T103
---

## Goal

T1413 found that only a generated entry point can currently start Preview. Make a candidate for the first real image launch that another team can package directly from the app folder. Use the existing viewer and the read-only declaration from D239.

Keep this off the installed image and out of the default handlers. T685 still owns concurrent documents and initial PDF size. T643 owns the design round.

## Done when

- [ ] Build an unchanged candidate twice with the current Kit. Compare the bundles and read their declarations. Keep the original path, including a non-text filename, through one image request.
- [ ] Check a second launch after closing the last document and make any remaining launch limitations explicit. No new window design, default registration, grant or multiple-document decision. Record what remains before installation.
