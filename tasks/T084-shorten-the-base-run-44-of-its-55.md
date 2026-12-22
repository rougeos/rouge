---
id: T084
title: Shorten the base run: 44 of its 55 minutes are set-up, not tests
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T05:47Z
---

## Goal

A run on main takes 55 minutes, and nothing in it waits for a runner (jobs start within seconds).

Its critical path is the x86_64 image job (22 min, of which 11 in a build where everything is already cached, 3 exporting, 4 on lint and measurements) followed by the slowest test job (32 min, of which only 11 are tests: 2 preparing the runner, 4 loading the images, 7 sealing, 8 installing to a disk).

Measured on run 50008435163. Find where those minutes go inside each step and cut what can be cut without weakening a check, so that agents and the coordinator wait less for every change.

## Done when

- [x] Each long step broken down from the logs, with the time of its parts
- [x] Cuts proposed, each with the minutes it should save and what it risks
- [x] The agreed cuts made on a branch, with a run that shows the new times

## Log

- 2026-12-17T21:54Z started
- 2026-12-17T21:59Z Profiled base run 50008435163 (and 49958575191 for comparison) from job logs.
  - Image x86_64: Build 11.3 min = ~3 min pulling 437 freedesktop-sdk artifacts and rebuilding rouge/layerkeep.bst (never saved to our cache, same key rebuilt every run on both arches), then 4 image elements composed one after another because buildstream.conf has builders:
  - 1 (oci/image 3.5 min, oci/test/image 3.6 min; rouge-nvidia will add a third).
  - Export 2.8 min (three checkouts and tars, seal-tools zstd -10 of 1.9 GB). Lint and measure 3.8 min (podman load of each image, ~20 podman runs, zstd -10 of 5 GB each ~28 s).
- 2026-12-17T21:59Z Test jobs: integrity boot = prepare 2.0 (95 s of it deleting preinstalled software with 85 GB already free), download 0.9, load 4.4 (zstd -d to a 5 GB file, then podman load re-extracts it: ~1.7 min per image),
  - seal 6.6 (three seals one after another, ~2.2 min each: kernel steps 41 s, ukify digest 36 s, reseal 30 s, digest check 24 s), install 7.7 (per disk: bootc install 45 s, warm read-back 59 s, cold read-back 90 s; the read-back forks one cat per object, 46k objects), tests 10.8.
  - Artifact download of the same 5.75 GB took 51 s to 9.8 min across jobs (short-1 9.8 min, tamper-1 6.4 min): the slowest jobs after boot were slow only because of the download.
- 2026-12-17T21:59Z Sometimes-slow: both image jobs of 50008435163 got 'Cache reservation failed: configured budget reached, cache read only', so main's cache was not saved;
  - aarch64 restored an older entry and built 11 elements instead of 7. Proposed cuts and estimates in the report to the coordinator (analysis only, nothing changed).
- 2026-12-17T22:00Z Second agent started on the cuts: work branch base/ci-fast from origin/main 7713e67
- 2026-12-17T22:08Z Batch 1 pushed on base/ci-fast (0b0de32): lint and measurements in their own jobs (both arches) beside the tests, lab waits for lint; P0/PN in integrity group 'product' without TEST disk;
  - streaming loads (os/tools/load-image); cleanup in background with disk sampling in test jobs;
  - parallel read-back in make-disk-subvol;
  - layerkeep cached. Cut 10 not done: the build summary does not give coverage's numbers (it counts only what the session pulled: 437 pulled vs 672 available remotely).
- 2026-12-17T22:12Z Cache housekeeping added to batch 1 (os/tools/gh-cache, coordinator's addition): each save checked against the cache list with a warning when refused;
  - older entries of each family pruned per ref (newest 2 and under-2h kept); housekeeping job sweeps merged/deleted branches (main only, dry run elsewhere);
  - usage recorded. Pushed 7ad, run 50170158209 replaces 50169319091 (cancelled at 5 min).
- 2026-12-17T22:36Z Found by the coordinator while waiting for main's run: since the Nvidia image was merged, the image job's Build step takes 43 minutes instead of 11, on every branch and both architectures.
  - 71 freedesktop-sdk elements are not in the public cache and are built from source in every run;
  - the workflow's cache entry for such artifacts was saved once per freedesktop-sdk version and never again, so nothing built later was kept.
  - Fixed on main (9513849): the entry is cumulative, named after the run, restored by prefix and saved whenever a run built any; a notice gives the count.
  - Also this evening: saving to the cache works again after the cleanup (three entries saved by main at 22:22 UTC), and the owner raised the Actions budget to 40 dollars;
  - a save above 10 GB is still to be seen
- 2026-12-17T22:37Z The 71 freedesktop-sdk elements built since this evening (main run 50163240781): not pulled in by the Nvidia elements.
  - All 71 (oci-builder, sign-file, cpio, dictionaries, xfsprogs, the python bootstrap set...) were in the TEST image's closure and pulled from the public cache in run 50008435163 this morning;
  - now the cache still lists them but its log says 'Remote does not have artifact ... cached' (data evicted upstream).
  - No dependency of ours to narrow; the cumulative entry (9513849) is the fix, and caching every pulled artifact (fdsdk-all entry, batch 2) guards against more evictions.
  - Merged origin/main into base/ci-fast (747c422), layers-series.yml restores by prefix.
- 2026-12-17T23:27Z Batch 1 run 50170158209 green (all jobs). Image x86_64 43.1 min (Build 36.7: the 71 freedesktop-sdk elements the public cache lost; export of 3 images 2.6 min, no lint).
  - Lint jobs 7.3 (x86_64) and 7.2 (aarch64), every check as before; the product image's tar sha256 and image id are identical to this morning's run (pack-oci gives the same bytes).
  - Test jobs: prepare 2.0 -> 0.5 min, load 1.7 -> 0.4-1.6 min per image, install 3.3 -> 1.1-1.4 min per disk (cold read-back 90 -> 10-16 s, all 46k objects, 0 unreadable), sealing deterministic.
  - Downloads of the image artifact 0.9 to 11.6 min (short-3 11.6) are now the largest variable.
  - Disk: test jobs peak at most ~41 GB above start, so without cleanup ~104 of 155 GB used: cleanup can be skipped there. Own cache saved (7.5 GB total, 20 entries).
- 2026-12-18T00:04Z Batch 2 pushed (run 50188942226): images and seal-tools composed with --builders 4 after their deps are built one at a time; seals side by side in integrity (2 per group) and updates (3 per job);
  - product image in its own artifact so test jobs download 3.9 instead of 5.8 GB; no cleanup in test jobs;
  - freedesktop-sdk's pulled artifacts saved once per key (fdsdk-all entry); merged origin/main (cumulative fdsdk entry, 9513849).
  - Cache usage 11.7 GB after main run 50174420668 saved its two fdsdk entries (2.9 GB each): saves above 10 GB succeed.
- 2026-12-18T00:05Z Cache above 10 GB: both cumulative freedesktop-sdk entries of main's run 50174420668 were saved (aarch64 2.75 GB at 23:53 UTC, x86_64 2.78 GB at 00:03 UTC).
  - The second was saved with 11.1 GB already stored, and the list of entries now adds up to 13.9 GB in 28 entries: the 10 GB wall is gone with the owner's budget of 40 dollars.
  - The two old 1.8 GB entries stay until the branches that still ask for them by exact key have merged main
- 2026-12-18T00:49Z The cumulative freedesktop-sdk entry was saved but never restored: the lookup used the plain key as its prefix, and GitHub returned the first entry ever saved, whose name is exactly that key (1.8 GB, 2026-12-16), in every run.
  - Read in the log of the first image job to finish after the save (base/ci-fast, aarch64: 'Cache restored from key: fdsdk-aarch64-d80a...', 68 elements built again, Build 27 min).
  - Fixed on main: the prefix now ends in '-run-', and a run that built none saves no new copy (the condition let a count of 0 through, so each run would have saved 2.8 GB per architecture)
- 2026-12-18T01:15Z Cache at its 50 GB limit (52.4 GB in 50 entries at 01:14 UTC): the five branch runs that started before the lookup fix each saved a 2.8 GB copy of the cumulative entry per architecture.
  - The coordinator deleted the ten branch copies, the two first entries with the plain key (superseded), and eight superseded entries of our own elements on base/accounts-space and main: 20 entries.
  - Main's two cumulative entries were restored by main's run with the fix (last used 01:00 and 01:01 UTC)
- 2026-12-18T01:19Z Run 50188942226 (batch 2), image jobs: cut 2 rejected.
  - On x86_64 the three images composed side by side took 16.8 to 18.0 min each (1107 s for the phase, against ~10.5 min one after another); on aarch64 two took 5.4-5.6 min against ~7.
  - Reverted (f-commit on base/ci-fast).
  - The run restored the plain fdsdk entry (the restore-keys trap) and built 71/68 freedesktop-sdk elements again. fdsdk-all entries saved: 8.2 GB raw, 3.72 (aarch64) and 3.78 GB (x86_64) compressed, export 65-130 s.
  - Saves above 10 GB succeeded ('Cache saved', checked by gh-cache);
  - usage reached 51.2 GB at 01:11 UTC and GitHub then evicted entries down to 20.6 GB (both plain fdsdk entries on main and the branches' -run- copies are gone; main's cumulative entries remain).
- 2026-12-18T01:35Z The corrected lookup is proven on main (run 50195713198, fff26a6): both image jobs restored the cumulative entry (fdsdk-<arch>-...-run-50174420668-1), built 0 freedesktop-sdk elements and saved no new copy.
  - Build step 16.1 min on x86_64 and 13.4 min on aarch64, against 49 and 41 min in the run before; image job 32 and 23 min, against 67 and 52
- 2026-12-18T01:48Z Run 50188942226 test jobs (green): cut 5 rejected, seals side by side were slower on 4-processor runners (tamper-2 two seals 5.1 min vs 4.2, product 5.5 vs 3.9, updates F three seals 11.4 vs 6.9);
  - reverted to one after another. Split artifact kept: test jobs' downloads 0.6-1.9 min this run (5.0 in lint, which takes all three).
  - Run 3 pushed (50204125586) with main merged (fff26a6: fdsdk restore by the -run- prefix), housekeeping of superseded entries, restored key and built count as a notice in every run.
- 2026-12-18T02:35Z Run 50204125586 (batch 1 + kept batch-2 parts, main merged) green in 43.8 min:
  - image x86_64 17.1 (Build 8.3: fdsdk entry restored by -run- prefix, 0 freedesktop-sdk elements built, Pull Queue 0 thanks to the fdsdk-all entry, layerkeep restored not built), lint 6.4 / 4.2, slowest test tamper-2 26.3 (tests 17.3).
  - Rebalanced SL1/SL2 to boot; os/tools/own-elements is now the one list for base.yml and repro.yml;
  - merged origin/main with base/graphics (graphics check moved with the lint job, graphics elements in the list, group kept). Final run 50210484107.
- 2026-12-18T03:07Z Run 50210484107 failed: x86_64 Build stopped after 1.8 min on a crates.io download in test/gfx-client.bst (cargo2 plugin: TypeError, a failed download returned None; upstream plugin bug, not this branch's change), and the summary step then exited 2 because a file was missing.
  - Fixed the summary step; merged origin/main (base/image-diet: rouge/firmware.bst added to os/tools/own-elements);
  - layers-series restore-keys now FDSDK_KEY-run-. aarch64 image 25.0 min (Build 16.4: new graphics deps), lint aarch64 5.3. Rerun 50214723060.
- 2026-12-18T04:01Z Rerun 50214723060 green in 50.9 min.
  - Image x86_64 27.9 (Build 19.4: fdsdk entry restored, 0 freedesktop-sdk elements built, but 25 own elements rebuilt because the merged graphics and firmware elements had no cached copy yet: anvil 4.3 min, gfx-client 2.9; 4 freedesktop-sdk artifacts, llvm among them, pulled because the fdsdk-all entry predates the graphics deps and is not saved again on an exact hit). aarch64 image 18.0.
  - Lint 7.4 / 2.3. Slowest test job tamper-1 22.4 after the rebalance (boot 21.0, tamper-2 20.9). own and kernel saves verified.
  - Steady state from 50204125586 plus this rebalance: about 17 + 22 = 40 min, against 78.2 on main 50195713198. Branch work finished; report to the coordinator.
- 2026-12-18T04:03Z Merged into main by the coordinator (6988e17) after reading the cache tool, the housekeeping job, the job graph and the small tools, with the result in spec 08 section 4.4 and the tools in os/README.md;
  - branch deleted. The merge started base run 50221684577 and, because repro.yml changed, repro run 50221684510 (the first to compare the graphics tools and the firmware element).
  - To read before this is marked done: main's run with the new layout, its lab job (lab.yml's change ran on no branch) and the housekeeping job's deletions
- 2026-12-18T05:31Z checked: Each long step broken down from the logs, with the time of its parts
- 2026-12-18T05:31Z checked: Cuts proposed, each with the minutes it should save and what it risks
- 2026-12-18T05:31Z checked: The agreed cuts made on a branch, with a run that shows the new times
- 2026-12-18T05:31Z Main's first run with the new layout (50221684577, 6988e17) read by the coordinator: every job green, the lab job included (its change had run on no branch) and the lint jobs beside the tests;
  - image jobs 28 and 18 min (new elements built once), slowest test job 23 min; 52 min from the image jobs' start to the last result.
  - The housekeeping job deleted 21 entries of merged branches and superseded ones; the cache stood at 36.2 GB in 59 entries after it.
  - A whole run with every cache warm is still to be measured (next run on main)
- 2026-12-18T05:31Z done
- 2026-12-18T05:47Z The warm run asked for: main run 50229568344 (03caf727), every cache warm, took 41 min from start to last result (05:05:55 to 05:47 UTC); image jobs 15 min each, slowest test job 23 min (tamper-1).
  - It started while the previous main run was still going (the two overlapped by 24 min), so main runs no longer queue behind one another
