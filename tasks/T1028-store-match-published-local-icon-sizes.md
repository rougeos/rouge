---
id: T1028
title: Store — Match published local icon sizes to the offered app
status: queued
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:34Z
parent: T508
---

## Goal

OS T807 confirmed how a local catalog names its icons. Preserve the declared filename, size and scale when preparing listings. Resolve the usable local variants for the exact match on the page and for each search result. An icon shared by several branches cannot identify the offered build.

Build on T987 and T1023. Keep the work independent of XML transport, caching, screenshots and UI. No image fetching, publication or network uploads.

## Done when

- [ ] Resolve scale-one 64 and 128 pixel cached PNG declarations including the .desktop.png form, independent of input order. Withhold ambiguous variants, keep sources separate and respect the existing behavior of conflicting duplicate listings.
- [ ] Exercise missing and invalid variants, conflicting branches, refresh and stale offers with the real listing and search code. Review the change and verify both Linux targets before landing.
