---
id: T2257
title: Cosmos — Give two visits to the same article different Back histories
status: in-progress
owner: apps-cosmos-pair
area: apps
created: 2026-12-28
updated: 2026-12-28T00:32Z
blocked: Waiting on hosted run 52195247393. Read all seven states and check the remaining page still responds after the other view closes.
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
- 2026-12-28T00:28Z The single-view run used its cached article for Back and Forward. A second view may already have loaded the destination before the left link is followed. The paired check will compare both public state readings and count actual requests separately.
- 2026-12-28T00:29Z The paired fixture checks seven states with separate readings from each mounted view. It records the right view’s changed reports and both first-frame counts. Removing the right view must issue no request. The left must then go Back and follow its link again.
  - Guarded shell, Python and TSX syntax checks, fixture inputs, source paths and the public command limits passed. The hosted result is needed before either criterion can be closed.
- 2026-12-28T00:29Z Reviewed the two live views, request counts, independent state and survivor checks. Started Linux arm64 run 52195247393 at f3d466dcd0 with the matching native module from 52191132108.
- 2026-12-28T00:29Z blocked: Waiting on hosted run 52195247393. Read all seven states and check the remaining page still responds after the other view closes.
- 2026-12-28T00:32Z Three minutes into the hosted wait. The previous two Linux trials ran their commands in 317 and 344 seconds. The primary comparison here is two identical titles and addresses with different Back states.
