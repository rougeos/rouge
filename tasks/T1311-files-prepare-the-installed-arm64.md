---
id: T1311
title: Files — Prepare the installed arm64 comparison for both copies
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:27Z
parent: T1238
---

## Goal

OS T1240 builds the arm64 trial package but its installed comparison runs only on x86_64. Find the smallest way to run those same seven steps on an isolated arm64 TEST image after the new desktop pin reaches main.

Rehearse with recorded or generated inputs only. Use existing OS tools wherever possible. No build, guest launch, download, credentials, network or changes to an existing machine.

## Done when

- [ ] Trace the required trial repository, image, matching framework and test inputs to what the build actually produces. Name any missing ingredient for OS.
- [ ] Rehearse a bounded comparison that fails on a missing or unsuccessful step. Describe isolation, cleanup and how the real test would be checked. Keep files in the private build folder and distinguish the rehearsal from an installed check.
