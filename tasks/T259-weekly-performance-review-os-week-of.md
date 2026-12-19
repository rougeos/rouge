---
id: T259
title: Weekly performance review, OS: week of 2026-12-24
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T10:49Z
---

## Goal

The weekly review of where the time and the resources go (AGENTS.md, coordinator responsibilities), due by 2026-12-24, build system and product. Measurements already in hand to start from: (1) Node built alone, cold, on hosted runners on 2026-12-19: arm64 59 min in one run and 89 min in another started 52 minutes later (runs 50464526129 and 50469217725); x86_64 over 110 min in the first and about 92 in the second, against 81 on its branch: a spread of 50 percent for the same sources, to explain from the step logs (runner model, cores, whether two cold builds shared a host) and to shorten (jobs, LTO, what of Node we do not need). (2) With Node restored, main's image jobs took 19 min (x86_64) and 25 min (arm64) in run 50475130589. (3) The variant kernel, cold: 84 min. (4) A branch's cache entry cannot be read by main, so each merge of an element with its own entry costs one cold build on main, and every branch that merges main before it is saved pays it too: say what would avoid it (building the entry on main by dispatch before the merge is one way). (5) Kit's native module, 9 to 14.5 min on arm64, x86_64 unmeasured. (6) Old published versions in the registry to clean. (7) The accounts O job grew by about 2 min with the services tests

## Done when

- [ ] A ranked list of cuts with a measurement for each, for the build system and for the product
- [ ] The ones worth doing are tasks on the board
