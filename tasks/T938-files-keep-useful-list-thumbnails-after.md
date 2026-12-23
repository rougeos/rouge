---
id: T938
title: Files — Keep useful list thumbnails after browsing large icons
status: done
owner: Files thumbnail agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:31Z
parent: T524
---

## Goal

A large grid thumbnail took the space of 36 list thumbnails in T934. Find out what people would pay in repeated work after switching views. Measure a bounded cache of generated entries under pressure before choosing a policy.

Reuse the T934 image helper and Kit T768 where feasible. Use scratch storage and generated images only. Keep access and freshness checks intact.

## Done when

- [x] Reuse a generated set of mixed images. Compare recent-use eviction with protected list space and separate size limits. Include repeated scrolling through a large grid followed by returning to a list.
- [x] Measure retained entries, allocated space and time to the first rows across fresh processes. Compare raw bytes and lossless compression off the main thread. Record the limits of the trial.
- [x] Recommend a starting limit and how the two views should share it. Return the evidence for the owner decision. Leave real persistence disabled.

## Log

- 2026-12-23T17:25Z started
- 2026-12-23T17:25Z Reusing the T934 arm64 helper and public T768 bundle in scratch. Six JPEG variants vary the crop, resolution, detail and orientation of the generated pattern.
  - Testing a shared recent-use limit, flexible list protection and a fixed split at a smaller budget to force eviction quickly. The real Files checks run on each source.
- 2026-12-23T17:27Z First pass with 60 mixed generated files and a 2 MiB payload limit. Recent-use eviction alone removed the whole list. Flexible protection kept 60 list pictures at a cost of two large icons. The fixed split left more space unused.
  - Comparing three repeats in fresh processes with five successive pages of 12, then scrolling back and returning to the list. Deflate runs in the worker.
- 2026-12-23T17:27Z Three runs each with 60 generated JPEGs in five successive groups of 12. List, grid forward, grid backward and return to list each used a fresh process. A 2 MiB image allowance forced eviction.
  - With lossless compression, recent-use eviction reused 41 large icons on the way back but 0 list pictures. Protecting list space reused 39 icons and all 60 list pictures. A fixed quarter split reused 30 icons and all 60 list pictures.
  - Returning to the list with flexible protection took 19 ms for the first item, 25 ms for the first 12 and 46 ms for all 60 at the median. Recent-use alone took 20, 57 and 233 ms. Peak allocated space with flexible protection was 2224128 bytes.
- 2026-12-23T17:27Z checked: Reuse a generated set of mixed images. Compare recent-use eviction with protected list space and separate size limits. Include repeated scrolling through a large grid followed by returning to a list.
- 2026-12-23T17:27Z With flexible protection and 2 MiB, raw RGBA retained 17 grid pictures and all 60 list pictures. Level-one deflate reduced grid bytes from 6528000 to 3032250. Worker compression and inflation averaged 1.40 and 0.32 ms per large picture.
  - At 4 MiB all 60 compressed grid pictures survived. Returning through the grid took 64 ms, down from 163 ms at 2 MiB. Six variations of one generated pattern, real arm64 JPEG reads, simulated scrolling and image registration, temporary SQLite and no desktop frame timing.
  - The cache uses a separate allowance for SQLite overhead. These small-scale tests do not predict a precise hit rate on a real drive.
- 2026-12-23T17:27Z checked: Measure retained entries, allocated space and time to the first rows across fresh processes. Compare raw bytes and lossless compression off the main thread. Record the limits of the trial.
- 2026-12-23T17:28Z Recommendation for owner review, no product change. Start with the T758 trial allowance of 32 MiB total including overhead and let large icons use any unused list reserve. Test a quarter reserved for the list against larger folders.
  - The owner choice is how much space to trade for keeping more recent large icons. Neither 32 nor 64 MiB was measured in this smaller trial.
  - Separately, T934 skipped a deleted original but left bytes until eviction. Recommend discarding on confirmed deletion or lost access and bounded eviction for uncertain absence. Whether to require earlier erasure remains open.
- 2026-12-23T17:28Z checked: Recommend a starting limit and how the two views should share it. Return the evidence for the owner decision. Leave real persistence disabled.
- 2026-12-23T17:29Z Reviewed the three repeated trials with 12 rows at a time. Under a 2 MiB compressed image limit the flexible split retained all 60 list thumbnails and 39 grid entries. The fixed split kept 30 grid entries. With only recent use, 41 grid entries remained and every list thumbnail was lost.
  - The first 12 list entries took 25 ms with protection and 57 ms without. Reading all 60 took 46 and 233 ms respectively. The proposed limit and removal policy are with the owner in T939.
- 2026-12-23T17:31Z done

## Result

Results on main in bf7e28ccf. With a 2 MiB test limit a flexible allowance kept all 60 list entries at the cost of two grid hits. The full list took 46 ms on return, against 233 ms with only recent use.
Tests used generated JPEGs, temporary storage and simulated display bindings. Retention remains with the owner in T939.
