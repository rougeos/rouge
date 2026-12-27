---
id: T2244
title: Onboarding — Use the shared lock screen exports in the first-run draft
status: queued
owner: apps-setup-look
area: apps
created: 2026-12-27
updated: 2026-12-27T23:28Z
parent: T497
---

## Goal

Kit T2218 now offers the public exports T2216 needed. Prepare a private patch to use them in the Onboarding sample while keeping the live preview and all design choices intact.

Find which parts belong only to the example and which shared pieces the actual setup app still needs.

## Done when

- [ ] Compare the T497 draft at 080dc7a7f with the package at d5ebc960d. Reuse the named exports and the current workspace pattern. Keep the bar alternatives and other unsettled choices visible in the comparison.
- [ ] Leave a small reproducible import and manifest comparison. Identify any interface mismatch and distinguish prototype-only scenery from a missing control. Leave both branches untouched.
