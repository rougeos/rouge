---
id: T2226
title: Cosmos — Reopen the right profile and Favorite after the app exits
status: queued
owner: apps-cosmos-restore
area: apps
created: 2026-12-27
updated: 2026-12-27T22:04Z
parent: T503
---

## Goal

D501 calls for resuming work across app restarts. In the Cosmos samples, profiles can both have a tab with the same number at the same site. Compare a cold reopen with an engine restart in T2133.

Use generated pages, both independent layout choices and all three Favorite behaviors from T2189. Check which saved facts let a person return to the right tab without attaching a Favorite to the wrong profile or a later tab that reused its number. Keep the storage design and Q543 open.

## Done when

- [ ] In a private data model, reopen the browser in each layout with two profiles at the same site. Follow a link from a Favorite, switch profiles, exit and return. Check the saved home and committed page separately.
- [ ] Check closing and reusing a tab number across a restart and an interrupted save. Provide reproducible cases, the minimal saved facts, limits of the trial and questions for Kit. No real browsing data, engine or UI checks.
