---
id: T2257
title: Cosmos — Give two visits to the same article different Back histories
status: in-progress
owner: apps-cosmos-pair
area: apps
created: 2026-12-28
updated: 2026-12-28T00:28Z
parent: T503
---

## Goal

Test two mounted Kit WebViews with different histories at exactly the same article. Follow a link in one, check its neighbor stays put, then remove one view and navigate the survivor. This tests a prerequisite for distinguishing a Favorite from another tab with the same address.

Use only the two local pages and public component in a temporary hosted Linux fixture. Do not change either preview, use real accounts or infer that views have separate profiles.

## Done when

- [ ] Reach the same article with two different Back states. Check both titles, addresses, Back and Forward availability and link targeting. Record the requests.
- [ ] Close one view. Check that the remaining view can still navigate. Report the precise scope or first failure to Kit and separate mounted views from persistent tabs and profiles.

## Log

- 2026-12-28T00:28Z started
