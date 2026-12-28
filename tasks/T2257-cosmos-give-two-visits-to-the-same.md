---
id: T2257
title: Cosmos — Give two visits to the same article different Back histories
status: done
owner: apps-cosmos-pair
area: apps
created: 2026-12-28
updated: 2026-12-28T00:38Z
parent: T503
---

## Goal

Test two mounted Kit WebViews with different histories at exactly the same article. Follow a link in one, check its neighbor stays put, then remove one view and navigate the survivor. This tests a prerequisite for distinguishing a Favorite from another tab with the same address.

Use only the two local pages and public component in a temporary hosted Linux fixture. Do not change either preview, use real accounts or infer that views have separate profiles.

## Done when

- [x] Reach the same article with two different Back states. Check both titles, addresses, Back and Forward availability and link targeting. Record the requests.
- [x] Close one view. Check that the remaining view can still navigate. Report the precise scope or first failure to Kit and separate mounted views from persistent tabs and profiles.

## Log

- 2026-12-28T00:28Z started
- 2026-12-28T00:28Z The single-view run used its cached article for Back and Forward. A second view may already have loaded the destination before the left link is followed. The paired check will compare both public state readings and count actual requests separately.
- 2026-12-28T00:29Z The paired fixture checks seven states with separate readings from each mounted view. It records the right view’s changed reports and both first-frame counts. Removing the right view must issue no request. The left must then go Back and follow its link again.
  - Guarded shell, Python and TSX syntax checks, fixture inputs, source paths and the public command limits passed. The hosted result is needed before either criterion can be closed.
- 2026-12-28T00:29Z Reviewed the two live views, request counts, independent state and survivor checks. Started Linux arm64 run 52195247393 at f3d466dcd0 with the matching native module from 52191132108.
- 2026-12-28T00:29Z blocked: Waiting on hosted run 52195247393. Read all seven states and check the remaining page still responds after the other view closes.
- 2026-12-28T00:32Z Three minutes into the hosted wait. The previous two Linux trials ran their commands in 317 and 344 seconds. The primary comparison here is two identical titles and addresses with different Back states.
- 2026-12-28T00:36Z unblocked
- 2026-12-28T00:36Z Hosted arm64 run 52195247393 passed at f3d466dcd0. The left page followed a link to A winter crossing. Both pages then had identical titles and addresses. Back was available only on the left. The right page stayed unchanged through Back and Forward on the left.
  - After closing the right view the left page still went back and followed the link again. All seven readings passed. The server received two initial requests and two link clicks. History navigation and removal made none. Preparation took 50 seconds and the command took 317 seconds.
- 2026-12-28T00:36Z checked: Reach the same article with two different Back states. Check both titles, addresses, Back and Forward availability and link targeting. Record the requests.
- 2026-12-28T00:36Z checked: Close one view. Check that the remaining view can still navigate. Report the precise scope or first failure to Kit and separate mounted views from persistent tabs and profiles.
- 2026-12-28T00:38Z done

## Result

Two live views on Linux arm64 had separate histories for the same article. Closing one left the other able to go back and follow a link. This checks two mounted views. The browser still needs independent page lifetime and real profile storage.
