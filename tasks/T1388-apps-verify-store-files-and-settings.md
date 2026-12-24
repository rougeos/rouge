---
id: T1388
title: Apps — Verify Store, Files and Settings with the new storage reader
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
blocked: Waiting for the next Kit build after 1bd7fb761, results on both Linux targets and comparison with main. Settings requires T1379.
parent: T118
---

## Goal

Check the twelfth joint build against the reviewed changes to Store visits and catalog search, interrupted transfers in Files and disk usage in Settings. Include Kit’s new storage types where available.

Separate the measured controller results from the installed image and the screens under design.

## Done when

- [x] Check the proposed changes together on Linux arm64. Compare service calls and results with the previous build and check disk accounting on incomplete reports.
- [ ] Verify both Linux results on the accepted revision, compare the exact inputs on main and identify anything still outstanding.

## Log

- 2026-12-24T10:22Z started
- 2026-12-24T10:22Z Kit took 83c171e12 and dd17795b1 for the twelfth build. Reviewing the search and disk changes on the same app sources with the storage interface from T1379.
- 2026-12-24T10:23Z On 1bd7fb761 with the T1379 package interface at b30bb78a3 and the four patches, the combined Apps tree is c4507496d. The arm64 Linux check took 26 seconds with no queue. Strict types and all five app structure checks passed.
  - 681 tests passed with one decoder skip. The 46 mounted Store results were byte identical to the earlier candidate, and the 24 restart and 23 removal trials matched. All 156 storage combinations passed. The 18 Files placement cases and nine Preview frames still agree.
- 2026-12-24T10:23Z checked: Check the proposed changes together on Linux arm64. Compare service calls and results with the previous build and check disk accounting on incomplete reports.
- 2026-12-24T10:26Z Added T1387 to the combined comparison. Linux arm64 passed 683 tests with the single decoder skip. All recordings and disk cases matched. Sent Kit the five verified commits. With T1379 the expected Apps tree is f7447350b.
- 2026-12-24T10:26Z blocked: Waiting for the next Kit build after 1bd7fb761, results on both Linux targets and comparison with main. Settings requires T1379.
- 2026-12-24T10:26Z Kit accepted the four Files and Store changes. Settings follows the storage reader if its x86_64 failure is resolved in time. Otherwise it will be in the following build.
