---
id: T934
title: Files — Measure thumbnail reuse with the real picture helper
status: done
owner: Files thumbnail agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:25Z
parent: T524
---

## Goal

The T758 trial used simulated image costs. Run the production reader on generated images with the real decoder. Compare how long the first visible rows take and how much a second opening can save.

Use only isolated fixtures. Keep real thumbnail writes off in Files. T756 establishes the excluded storage and T768 covers reusing checked pixels after a restart. Report any simulated part separately.

## Done when

- [x] Measure the real helper on generated files and the existing Files queue with two background slots. Compare visible list sizes and the larger grid target. Record when Quick Look can start under load.
- [x] Separate initial read, repeat and reuse costs. Report cache space for the measured dimensions, the effect of a missing or changed original, and any work that still requires T768 or the installed app.
- [x] Compare the choices for size and retention with T758 and bring consequential choices back to the owner before changing persistence.

## Log

- 2026-12-23T17:19Z started
- 2026-12-23T17:20Z Confirmed the list uses 16 pt and the T775 trial grid uses 96 pt. Measuring 16, 32, 96 and 192 pixel bounds with the real two-slot queue and the arm64 JPEG decoder. T758’s scratch database will hold generated results only.
- 2026-12-23T17:21Z The four-row smoke check passed. Quick Look started with two real thumbnail helpers active. A changed file missed the generated cache and a deleted file was absent from the listing.
  - Now timing 60 separate generated JPEG copies in fresh processes. The scratch worker uses a private temporary filesystem. Host file opening and pixel registration are controlled, with the actual Files queue, source checks and Kit helper reader.
- 2026-12-23T17:22Z T768 candidate 722be7335 passed a focused smoke check. Used public readPixels and a copied image in the simulated host, then transferred the same checked buffer to a worker. Fresh-process reuse needed no decode.
  - Full rows are being measured separately from the earlier reader. The simulation covers the native image and file binding. The helper, byte checks, worker transfer and source checks run for real.
- 2026-12-23T17:23Z Baseline at 930da6747 on arm64 Linux, three runs each with 60 separate copies of one generated 12 MP JPEG. The 16, 32, 96 and 192 pixel bounds took 1885, 1553, 1949 and 2840 ms cold at the median.
  - Uncached repeats took 1778, 1685, 1718 and 2405 ms. Warm generated SQLite took 46, 32, 49 and 62 ms across fresh processes. Timings end at queue notification, with controlled pixel registration and Linux temporary storage.
  - All 12 Quick Look requests spawned a helper with both thumbnail helpers active. Median 1.95 ms from request to spawn and 67.74 ms to checked 1024 × 768 pixels. No visible frame measured.
- 2026-12-23T17:23Z checked: Measure the real helper on generated files and the existing Files queue with two background slots. Compare visible list sizes and the larger grid target. Record when Quick Look can start under load.
- 2026-12-23T17:24Z Public T768 at 722be7335, one separate 60-row replay per size. Cold 2006, 1991, 2486 and 1438 ms. Uncached repeat 1479, 1646, 2658 and 1456 ms. Fill 1998, 1852, 2144 and 1828 ms.
  - Warm 74, 64, 46 and 58 ms with no decodes. All 2522 file opens closed. Quick Look started with both slots busy four times out of four. One changed file decoded again. A deletion left 58 hits and one changed row visible, with the old record awaiting eviction.
  - The candidate transferred the original checked buffer to a worker after a simulated native copy. The installed app, excluded storage under T756, mixed content and real frame costs remain untested.
- 2026-12-23T17:24Z Using the T758 trial ceiling of 30 MiB for generated SQLite data, the four sizes retained 25840, 9392, 1072 and 268 entries in separate runs. T758 held 9568 mixed 32 px samples.
  - A 192 × 144 grid thumbnail used 110592 RGBA bytes, 36 times the 32 × 24 list picture. Level-one deflate took this one sample to 65036 bytes at median 1.57 ms encode and 0.37 ms decode. No format chosen.
  - Reported retention choices to the apps coordinator. Test protecting list capacity from grid churn and compressing off the foreground thread. Keep the budget and grid retention for owner review before persistence changes. No live writes.
- 2026-12-23T17:24Z checked: Separate initial read, repeat and reuse costs. Report cache space for the measured dimensions, the effect of a missing or changed original, and any work that still requires T768 or the installed app.
- 2026-12-23T17:24Z checked: Compare the choices for size and retention with T758 and bring consequential choices back to the owner before changing persistence.
- 2026-12-23T17:25Z Reviewed the arm64 replay, T768 pixel handoff and the allocated database size. The matched warm requests did no decoding. Quick Look started with both slots occupied in all 16 trials.
  - A missing source was skipped but its old cache entry remained. Check eviction separately from display. T938 takes the cost and sharing options forward before the owner decision.
- 2026-12-23T17:25Z done

## Result

Results are on main at 37b22aa3d. With the real JPEG helper and T768 on Linux arm64, 60 cached images took 46 to 74 ms in a fresh process. Quick Look started alongside both thumbnail workers in all 16 trials.

The file and picture bindings were simulated. T938 covers the budget trade-off and T756 the installed location.
