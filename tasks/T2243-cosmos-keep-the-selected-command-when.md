---
id: T2243
title: Cosmos — Keep the selected command when palette results change
status: queued
owner: apps-cosmos-command
area: apps
created: 2026-12-27
updated: 2026-12-27T23:18Z
parent: T503
---

## Goal

A person chooses a tab or Favorite in the palette. Another tab receives a new title, moves in the results or closes just before the command runs. A row number can still point to a different action.

Try real generated palette actions from the samples in a private controller experiment. Leave unfinished typing, ranking and selection behavior open for the design review.

## Done when

- [ ] Show the smallest example in which the same query and index identify different results. Count the tab, profile, history and Favorite effects from an ordinary press and a deliberately delayed one, including two tabs at the same address.
- [ ] Compare resolving the chosen action against current state with replaying an old closure or using the current row number. Check an action that disappears and a still-valid selection through a harmless update. Keep the preview unchanged and record what is simulated.
