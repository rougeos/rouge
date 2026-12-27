---
id: T2183
title: Cosmos — Keep a site question with its tab during a profile swipe
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:04Z
parent: T503
---

## Goal

The same site is open in two profiles. One tab asks a question as the person starts switching profiles. Work through which page and profile the person sees and which question remains relevant. Compare a cancelled swipe with a completed one, then return to the first profile.

Use the proposed WebView interface and D255 for a design walkthrough. Cover both tab positions and both address controls. Keep the current preview unchanged. No live requests or decisions on remembering answers.

## Done when

- [ ] Describe the sequence for a cancelled swipe, a completed switch and returning to the original tab. Show what happens if the tab navigates, closes or is replaced while away.
- [ ] Distinguish what the app can show using the current proposal from what needs Kit. Include a minimal example for each missing event or identity. Keep open product choices explicit.
