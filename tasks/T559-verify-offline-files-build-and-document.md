---
id: T559
title: Verify offline Files build and document its image requirements
status: queued
owner: Files delivery agent
area: apps
created: 2026-12-22
updated: 2026-12-22T18:06Z
parent: T117
---

## Goal

Prepare the Files inputs for the development image, using the landed app and the existing lock. T299 and T519 cover the image and activation.

Keep build and runtime requirements in the app folder so Kit and OS can check the next pin. Distinguish the landed entry from the later windowless version in T552.

## Done when

- [ ] Build the installable directory from the prepared workspace with no network, verify its contents and compare the external dependencies against the parent of the Files merge.
- [ ] Record data and licensing, runtime files, services and bus use in apps/files. Check the handoff with Kit and OS.
