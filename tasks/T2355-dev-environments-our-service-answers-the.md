---
id: T2355
title: Dev environments: our service answers the name that apps ask for host commands
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T10:04Z
parent: T826
---

## Goal

The name that apps use to run commands on the computer belongs to a service of ours, and nothing runs on the computer through it (D457).

## Done when

- [ ] Our service owns the name and answers what starting an app needs
- [ ] Flatpak's own helper for it is not in the image, and every build checks who owns the name
- [ ] Every test with apps stays green
