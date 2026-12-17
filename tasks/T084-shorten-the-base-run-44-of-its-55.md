---
id: T084
title: Shorten the base run: 44 of its 55 minutes are set-up, not tests
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T22:12Z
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
