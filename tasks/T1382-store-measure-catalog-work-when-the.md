---
id: T1382
title: Store — Measure catalog work when the installed version changes
status: done
owner: Store agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:17Z
parent: T851
---

## Goal

When a job finishes or the person returns to a staged update, the Store reads the local inventory. Check what this does to searches already in use or still loading. Compare a routine visit, a restart, a new installation, a refresh and loss of the service.

Use the current Store together with T1375. Keep listings tied to the right source, including replacement at the same name and timestamp. The reader delivery and persistence choices belong to T1003 and T892.

## Done when

- [x] Measure catalog reads and cancellations per source, icon reads, local checks and remote requests on repeat visits and off-page completion. Show whether old search results stay usable, disappear, or can be mistaken for a replacement.
- [x] Report a reproducible comparison, including a delayed source and same-metadata replacement. Identify the smallest improvement supported by the evidence or explain why a reread is necessary. Keep production and design unchanged.

## Log

- 2026-12-24T10:10Z started
- 2026-12-24T10:11Z The Store trees at 1bd7fb761 and de37be97c are identical before T1375b. I am applying the reviewed T1375b patch in a fresh generated archive. Store binds each catalog and search to a specific List. An aborted source or icon read holds one of two slots until it settles, so the trial will compare returning while one and both slots are held.
- 2026-12-24T10:12Z Mounted inventory, jobs, actions, catalogs and icons together over two generated sources. An ordinary offer return kept eight rows and all result icons and read the page icon once. A staged return, job completion, explicit Refresh or reconnect dropped the search during List and then read both catalogs and eight visible icons again. An identical Watch answer cost nothing.
  - Equal source metadata with changed catalog rows and pictures was distinguished after a new List. Next I am holding earlier catalog and picture reads across that change and measuring larger inputs.
- 2026-12-24T10:14Z All 17 generated mounted checks passed twice. One stalled catalog allowed the other slot to read both sources. Two retired reads blocked all new search work until one settled, while Access and Look still completed. Two stuck icon reads blocked pictures only. Late answers published no stale replacement.
  - An ordinary visit after a simulated external swap reused the old page listing and icon even when the new Look returned a different name or no catalog listing for that branch. Reload corrected both. The selected app ID, source and branch stayed the same. This is a mismatch in the supplied detail, with no evidence of a different install target.
- 2026-12-24T10:14Z checked: Measure catalog reads and cancellations per source, icon reads, local checks and remote requests on repeat visits and off-page completion. Show whether old search results stay usable, disappear, or can be mistaken for a replacement.
- 2026-12-24T10:15Z Run bash build/t1382/replay. Both 17-case runs produced identical functional traces. For eight generated sources of 512 entries, staged returns took 44.55 and 44.62 ms median process CPU versus 0.53 and 0.78 ms on ordinary visits. This includes the mounted test harness and excludes real file work or display.
  - Keep revalidation across List answers. Within one reading, catalogSearch currently prepares comparison text for 18,432 rows over eight batches of 512. Reusing the earlier normalized keys within that reading would avoid repeating work without assuming lasting catalog identity. See build/t1382/README.md for the call counts, identity gap and reader limits.
- 2026-12-24T10:15Z checked: Report a reproducible comparison, including a delayed source and same-metadata replacement. Identify the smallest improvement supported by the evidence or explain why a reread is necessary. Keep production and design unchanged.
- 2026-12-24T10:17Z All 17 checks passed independently. For eight sources and 4,096 rows, the staged return repeated eight catalog and 24 visible icon reads. Median process time was 55.88 ms of CPU against 0.46 ms for a routine return.
  - Equal paths and timestamps missed changed content. Keep a new read per inventory. T1385 measures reducing repeated normalization within that reading. The measurements exclude the real decoder and display.
- 2026-12-24T10:17Z done

## Result

A new inventory correctly invalidated old catalog and icon results. Without one, a fresh offer could disagree with earlier text or artwork. Hold conflicting details back when connecting the app page.

Only two reads may run at once, so a canceled reader needs to release its slot promptly. T1385 covers repeated work within a reading.
