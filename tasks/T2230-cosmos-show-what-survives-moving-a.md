---
id: T2230
title: Cosmos — Show what survives moving a collection of saved links
status: done
owner: apps-cosmos-import
area: apps
created: 2026-12-27
updated: 2026-12-27T22:23Z
parent: T503
---

## Goal

The browser should work for people coming from Arc or Chrome. T2059 found conflicting descriptions of nested folders. T2064 leaves importing open. Give the owner a concrete way to judge how much each route could preserve without deciding on a format or a feature.

Use only small generated examples and published information. Include the same site in two profiles, a saved address with a different live article, duplicates under renamed folders and a temporary tab. Keep this independent of the preview and real user data.

## Done when

- [x] Compare what a links-only list, a bookmark tree and a full tab collection can express. Separate what the source provides from what a destination could infer. Cite evidence and flag unknowns.
- [x] Work one small example through the three Favorite choices and show what would be lost, copied twice or assigned to the wrong profile. Leave a reproducible offline example and a short recommendation for review. No importer or access to installed profiles.

## Log

- 2026-12-27T22:20Z started
- 2026-12-27T22:21Z Arc’s desktop export guide describes Markdown sections per Space. The later FAQ promises links after sign-out. Neither establishes which address survives a detour. Dia’s 12 November notes confirm nested groups and direct import of unpinned tabs, without resolving the conflicting accounts of folder migration.
  - Chrome documents HTML bookmarks. The public writer keeps named subfolders recursively but lifts entries under Other and Mobile up a level.
- 2026-12-27T22:21Z I checked the indexed Arc export instructions against the shutdown FAQ. The earlier guide names sections for each Space. The later help page guarantees only a list of links.
  - The November release notes for Dia show nested groups and imports of unpinned tabs. Their capacity does not tell us how a particular source folder is converted.
  - I checked Chrome’s HTML writer too. The two special roots for other and mobile bookmarks disappear. Their children move up one level.
- 2026-12-27T22:21Z Five generated entries gave three distinct addresses. Merging solely by URL dropped two placements. Sharing one live Journal tab across both profiles sent Personal Back to the Studio predecessor. Keeping the two names above Notes preserved both Chart placements.
  - A bookmark opened the front page twice when the first copy stayed open. Both linked designs instead resumed the correct article until Close. Only the richer hypothetical input supplied that relationship.
- 2026-12-27T22:22Z checked: Compare what a links-only list, a bookmark tree and a full tab collection can express. Separate what the source provides from what a destination could infer. Cite evidence and flag unknowns.
- 2026-12-27T22:22Z checked: Work one small example through the three Favorite choices and show what would be lost, copied twice or assigned to the wrong profile. Leave a reproducible offline example and a short recommendation for review. No importer or access to installed profiles.
- 2026-12-27T22:22Z The proposed addition and repeatable offline example are with Apps. Saving one Favorite for every Space gave three copies of two shared items in the generated case. Keep distinct placements unless the source identifies the same shared item. The owner’s choice remains open. No profile or real export was accessed.
- 2026-12-27T22:23Z I repeated the five-item trial. All six profile and Favorite combinations matched the report. The two linked designs resumed different histories for the same article. The same two Favorites produced three shortcuts when copied once per Space.
  - Added the example to the study. The worksheet still offers both source choices. Its sample controls preserved the draft through all 36 view combinations and six filters. All 38 images and 15 local links resolved.
- 2026-12-27T22:23Z done

## Result

The Arc and Chrome study now compares five generated items under three ways of carrying saved links and history. Merging by address lost two placements. Importing once per Space duplicated a shared Favorite. The choices remain open in T2064. No real profiles or exports were used.
