---
id: T987
title: Store — Keep the offered build’s own listing when search shows another branch
status: queued
owner: Store catalog agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:13Z
parent: T508
---

## Goal

Keep one search result per source and app. When the app page receives an offer, show local text and artwork only for the exact Flatpak bundle from that source.

Build the matching logic in the Store and check it with generated entries and the existing controller. No network reader, cache, install operation or change to the design is needed. T892 and T893 remain open.

## Done when

- [ ] Match app ID, source, architecture and branch from the bundle. Check default, stable and byte order for search, a different branch for the offer, conflicting entries and absent details.
- [ ] Reproduce the T979 refresh and late answer cases. Verify an old catalog cannot supply details to a new inventory even if the path, time and offer are the same. Measure query cost with thousands of entries.
- [ ] Review the nonvisual change and run the Store checks on both Linux architectures before landing. Record the remaining reader and installed checks separately.
