---
id: T2114
title: Kit — Flag a missing app manifest in the fast workspace check
status: queued
owner: apps-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T15:46Z
parent: T2112
---

## Goal

A new visible folder under apps with a source file and no package.json passes kit/tests/tools/lock-check.mjs. The image resolver then refuses the tree. T2112 reproduced this for the Onboarding and Cosmos samples. Notes and its two lock entries passed both checks.

Catch the mismatch before a combined build. Keep the resolver strict and leave preview branches alone.

## Done when

- [ ] Compare the two tools on a missing manifest, a missing lock entry and a valid app. Include an ordinary file and a hidden directory.
- [ ] Show the app name and next step early, verify the existing workspaces and check the committed candidate with the image resolver.

## Log

- 2026-12-27T15:46Z assigned: apps-coordinator
- 2026-12-27T15:46Z Kit asked Apps to take the fast check. OS notified. The image resolver stays strict.
