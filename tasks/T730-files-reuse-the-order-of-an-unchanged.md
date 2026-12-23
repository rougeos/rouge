---
id: T730
title: Files — Reuse the order of an unchanged folder across views
status: queued
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:40Z
parent: T729
---

## Goal

T729 avoided 64 of 96 sorts by reusing one unfiltered order and its exact-name index per immutable listing. Apply the measured approach to Files. Give Open and Save the same synchronous preparation without sharing searches, navigation, selection or drafts.

Keep the current rendering and locale rules. Retain no snapshot after the cache and the last reader release it. No change to what goes on disk or to the folder cache limits.

## Done when

- [ ] Share one unfiltered order for an identical successful snapshot, direction and collator. Exclude pending or failed reads and searches. Preserve stable ordering and exact keys.
- [ ] Check the browser and concurrent dialog controllers on generated folders. Cover search, reversed order, replacement, cancellation and cache eviction. Confirm that different choices cannot affect one another.
- [ ] Measure actual sort counts, preparation time and retention using the app code on Linux. Compare single cold reads and warm pairs. Review and land after both architectures pass.
