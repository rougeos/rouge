---
id: T051
title: Nvidia: merge the branch; the lab image runs Nvidia's driver
status: in-progress
owner: nvidia agent
area: os
created: 2026-12-17
updated: 2026-12-17T05:11Z
---

## Goal

Bring base/nvidia up to date with main and merge it, so that the lab image built from main loads Nvidia's driver on the lab desktop's RTX 5080 (D142, D156; specs/28-hardware-profiles.md). Then repeat the sleep tests there with the suspend watchdog kernel.

## Done when

- [x] CI green on the branch's final commit; reproducibility check read
- [x] Reviewed and merged to main by the coordinator
- [ ] Lab desktop on main's image with Nvidia's driver; short sleep tests recorded

## Log

- 2026-12-17T02:16Z Where things stand: the branch is merged with main twice, most recently today. The Nvidia modules build against main's current kernel. On the first merge, every CI job passed: both images, integrity, updates and accounts. The image job now checks that Nvidia's licence sits beside its files in the test image and that the product image has none of them.
- 2026-12-17T02:16Z Layer budget raised from 100 to 110, from a measurement. The base image has 37 large components with a layer of their own and the test image with Nvidia has 39, so nothing has to share a layer. Under 100 there was room for only 38. Specs 28 and 29 are updated, and spec 28 now cites D156 and says what the lab image carries.
- 2026-12-17T02:16Z Correction: a merge commit with an unresolved conflict was pushed by mistake. The next commit fixed it without rewriting history. The final commit has the branch's own name removed from the workflow triggers. CI started by hand on it, and a bit-for-bit reproducibility run on the branch is in progress.
- 2026-12-17T05:07Z Reproducibility check read: two builds from scratch on two runners came out identical, the Nvidia modules, Nvidia's files and the test image with them included, as were the sealed results. Run 49923719939. CI on the branch's final commit was green: run 49950381186, with images, integrity, updates and accounts.
- 2026-12-17T05:07Z checked: CI green on the branch's final commit; reproducibility check read
- 2026-12-17T05:07Z Stage 1 finished from my side; the coordinator merged it to main.
- 2026-12-17T05:11Z Coordinator: both runs on the branch were green; reviewed and merged to main as 9c8c4aa. Main's build 49980993476 and the reproducibility run 49980993622 are running on the combined tree
- 2026-12-17T05:11Z checked: CI green on the branch's final commit; reproducibility check read
- 2026-12-17T05:11Z checked: Reviewed and merged to main by the coordinator
