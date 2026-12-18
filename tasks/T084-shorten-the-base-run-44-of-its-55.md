---
id: T084
title: Shorten the base run: 44 of its 55 minutes are set-up, not tests
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T23:27Z
---

## Goal

A run on main takes 55 minutes, and nothing in it waits for a runner (jobs start within seconds). Its critical path is the x86_64 image job (22 min, of which 11 in a build where everything is already cached, 3 exporting, 4 on lint and measurements) followed by the slowest test job (32 min, of which only 11 are tests: 2 preparing the runner, 4 loading the images, 7 sealing, 8 installing to a disk). Measured on run 50008435163. Find where those minutes go inside each step and cut what can be cut without weakening a check, so that agents and the coordinator wait less for every change.

## Done when

- [ ] Each long step broken down from the logs, with the time of its parts
- [ ] Cuts proposed, each with the minutes it should save and what it risks
- [ ] The agreed cuts made on a branch, with a run that shows the new times

## Log

- 2026-12-17T21:54Z started
- 2026-12-17T21:59Z Profiled base run 50008435163 (and 49958575191 for comparison) from job logs. Image x86_64: Build 11.3 min = ~3 min pulling 437 freedesktop-sdk artifacts and rebuilding rouge/layerkeep.bst (never saved to our cache, same key rebuilt every run on both arches), then 4 image elements composed one after another because buildstream.conf has builders: 1 (oci/image 3.5 min, oci/test/image 3.6 min; rouge-nvidia will add a third). Export 2.8 min (three checkouts and tars, seal-tools zstd -10 of 1.9 GB). Lint and measure 3.8 min (podman load of each image, ~20 podman runs, zstd -10 of 5 GB each ~28 s).
- 2026-12-17T21:59Z Test jobs: integrity boot = prepare 2.0 (95 s of it deleting preinstalled software with 85 GB already free), download 0.9, load 4.4 (zstd -d to a 5 GB file, then podman load re-extracts it: ~1.7 min per image), seal 6.6 (three seals one after another, ~2.2 min each: kernel steps 41 s, ukify digest 36 s, reseal 30 s, digest check 24 s), install 7.7 (per disk: bootc install 45 s, warm read-back 59 s, cold read-back 90 s; the read-back forks one cat per object, 46k objects), tests 10.8. Artifact download of the same 5.75 GB took 51 s to 9.8 min across jobs (short-1 9.8 min, tamper-1 6.4 min): the slowest jobs after boot were slow only because of the download.
- 2026-12-17T21:59Z Sometimes-slow: both image jobs of 50008435163 got 'Cache reservation failed: configured budget reached, cache read only', so main's cache was not saved; aarch64 restored an older entry and built 11 elements instead of 7. Proposed cuts and estimates in the report to the coordinator (analysis only, nothing changed).
- 2026-12-17T22:00Z Second agent started on the cuts: work branch base/ci-fast from origin/main 7713e67
- 2026-12-17T22:08Z Batch 1 pushed on base/ci-fast (0b0de32): lint and measurements in their own jobs (both arches) beside the tests, lab waits for lint; P0/PN in integrity group 'product' without TEST disk; streaming loads (os/tools/load-image); cleanup in background with disk sampling in test jobs; parallel read-back in make-disk-subvol; layerkeep cached. Cut 10 not done: the build summary does not give coverage's numbers (it counts only what the session pulled: 437 pulled vs 672 available remotely).
- 2026-12-17T22:12Z Cache housekeeping added to batch 1 (os/tools/gh-cache, coordinator's addition): each save checked against the cache list with a warning when refused; older entries of each family pruned per ref (newest 2 and under-2h kept); housekeeping job sweeps merged/deleted branches (main only, dry run elsewhere); usage recorded. Pushed 7ad, run 50170158209 replaces 50169319091 (cancelled at 5 min).
- 2026-12-17T22:36Z Found by the coordinator while waiting for main's run: since the Nvidia image was merged, the image job's Build step takes 43 minutes instead of 11, on every branch and both architectures. 71 freedesktop-sdk elements are not in the public cache and are built from source in every run; the workflow's cache entry for such artifacts was saved once per freedesktop-sdk version and never again, so nothing built later was kept. Fixed on main (9513849): the entry is cumulative, named after the run, restored by prefix and saved whenever a run built any; a notice gives the count. Also this evening: saving to the cache works again after the cleanup (three entries saved by main at 22:22 UTC), and the owner raised the Actions budget to 40 dollars; a save above 10 GB is still to be seen
- 2026-12-17T22:37Z The 71 freedesktop-sdk elements built since this evening (main run 50163240781): not pulled in by the Nvidia elements. All 71 (oci-builder, sign-file, cpio, dictionaries, xfsprogs, the python bootstrap set...) were in the TEST image's closure and pulled from the public cache in run 50008435163 this morning; now the cache still lists them but its log says 'Remote does not have artifact ... cached' (data evicted upstream). No dependency of ours to narrow; the cumulative entry (9513849) is the fix, and caching every pulled artifact (fdsdk-all entry, batch 2) guards against more evictions. Merged origin/main into base/ci-fast (747c422), layers-series.yml restores by prefix.
- 2026-12-17T23:27Z Batch 1 run 50170158209 green (all jobs). Image x86_64 43.1 min (Build 36.7: the 71 freedesktop-sdk elements the public cache lost; export of 3 images 2.6 min, no lint). Lint jobs 7.3 (x86_64) and 7.2 (aarch64), every check as before; the product image's tar sha256 and image id are identical to this morning's run (pack-oci gives the same bytes). Test jobs: prepare 2.0 -> 0.5 min, load 1.7 -> 0.4-1.6 min per image, install 3.3 -> 1.1-1.4 min per disk (cold read-back 90 -> 10-16 s, all 46k objects, 0 unreadable), sealing deterministic. Downloads of the image artifact 0.9 to 11.6 min (short-3 11.6) are now the largest variable. Disk: test jobs peak at most ~41 GB above start, so without cleanup ~104 of 155 GB used: cleanup can be skipped there. Own cache saved (7.5 GB total, 20 entries).
