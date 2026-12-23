---
id: T1101
title: Store — Measure search preparation as local catalogs arrive
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:14Z
parent: T508
---

## Goal

The Store needs to work for thousands of apps. T995 timed a complete search. T1065 now prepares search each time another local source arrives. Measure the time between a source becoming available and a usable search, including work repeated for earlier sources.

Use generated local entries, the real controller and isolated Linux runs. Exclude live service and UI work.

## Done when

- [ ] Compare one, two, four and eight enabled sources, keeping total listings fixed and then keeping listings per source fixed. Report the longest delay, cumulative preparation and normal query time with sample counts.
- [ ] Check result order, identities and counts against a full preparation, including a late source sorting first. Identify the measured bottleneck and smallest justified next change or report that none is needed.

## Log

- 2026-12-23T23:14Z started
- 2026-12-23T23:14Z Pinned f5c756ef4. Testing 5408 total rows and 2704 rows per source to align with T995 at two sources. Holding the first source until last while the second slot drains. Separating unchanged controller timing from a diagnostic breakdown of repeated normalization and display sorting.
