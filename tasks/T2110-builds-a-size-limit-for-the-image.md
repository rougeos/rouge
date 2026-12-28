---
id: T2110
title: Builds: a size limit for the image, waiting for a run that was started again, three images sealed side by side
status: done
owner: t-ci-small
area: os
created: 2026-12-27
updated: 2026-12-28T01:45Z
parent: T2098
---

## Goal

Three small cuts of the weekly review (T2098).

- Nothing limits the size of the product image today. It got 11 to 15 % smaller this week, and could grow back unseen.
- `ci-wait wait` answers at once with the old result when a run was just started again. It has led to a wrong reading three times.
- Every updates job seals its three images one after the other, about four and a half minutes in 18 jobs of each run.

## Done when

- [x] The lint jobs fail when /usr is over 3,100 MB or the packed layers are more than 3 % over a tracked figure; the commit that needs more raises it and says why
- [x] ci-wait waits for the attempt that was asked for, and says so when a rerun was never queued
- [x] Sealing the three images side by side is tried, with the time before and after (it was slower, and is taken back)

## Log

- 2026-12-27T15:17Z started
- 2026-12-27T15:19Z Read: ci-wait/github_runs, lint steps and reports of main's run 52106199605 (x86 /usr 2986 MiB, aarch64 /usr 3484 MiB, so aarch64 and Nvidia need limits of their own; layers in the image archive are uncompressed, so packed sizes are computed at the publishing compression)
- 2026-12-27T15:19Z ci-wait committed: wait takes only an answer asked for after it began; --rerun starts the failed jobs, checks the attempt rose, asks twice, else says never queued (exit 3). Self-test of 10 recorded cases passes
- 2026-12-27T15:21Z Size limit committed (not pushed yet): os/tools/image-size-check with self-test, limits in os/files/image-size-limits. Packed sizes come from the manifest of the image re-compressed as published. The first run is meant to be red: one limit deliberately low, the Nvidia lines missing, to read the figures
- 2026-12-27T15:30Z Sealing side by side committed (three at most; IG's A after two). Fault put in with a stand-in seal-image run over the step's own script: red, with that image's log, after the others ended
- 2026-12-27T15:31Z Trial of the side-by-side sealing: updates parts I, MS, K, IG, G by hand on main run 52119376345's image
- 2026-12-27T15:46Z Fourth cut (asked by the coordinator): os/tools/check-sources runs what 'lint (sources)' runs; the job calls it. On the Mac 27 pass, 2 need Linux, 62 s with the load at 25; red with a line taken out of settings-notices.toml. Committed, not pushed (the sealing trial is running)
- 2026-12-27T16:02Z Sealing trial 52130586777 green but SLOWER side by side: seal step I 248 to 281 s, MS 249 to 305, G 273 to 413, IG 217 to 224; only K better (596 to 493). Memory was not the limit (8.9 GB free at the least). Kernel steps of one image went 36 to 77 s. Diagnosing with timed logs and vmstat; pushed with the fault run for the two other checks
- 2026-12-27T16:24Z Run 52134474255: lint (sources) red on the job's own runner with the notices line out (28 others ok, the root and seal-image ones too). The lint jobs run the same check first, so they never reached the size check: cancelled my run, will push again without that fault
- 2026-12-27T16:28Z Part 3 reverted: with timed logs and vmstat, three or two seals at once are bound by the disk (about 220 MB/s written, iowait to 90 %, CPU idle). Pushed again without the notices fault, for the size check (one limit deliberately low, the Nvidia lines missing)
- 2026-12-27T17:02Z Size check seen red on real images (run 52137630734): x86_64 rouge /usr 2997 MB, packed 1154577202 (limit set low on purpose); rouge-nvidia 3565, 1317839598 (no line); aarch64 rouge 3495, 1465365217 (no line). Now trying ci-wait --rerun on that run
- 2026-12-27T17:11Z Done and pushed (head c39507ee5, [skip ci]): ci-wait --rerun proven on the real run 52137630734 (attempt 2 queued and waited for, exit 1). Limits set from the figures: x86_64 3100 MB / 1189000000, Nvidia 3710 / 1357000000, aarch64 3620 / 1509000000. The sealing is left as it was. Open: the coordinator's full run before landing
- 2026-12-27T17:11Z checked: The lint jobs fail when /usr is over 3,100 MB or the packed layers are more than 3 % over a tracked figure; the commit that needs more raises it and says why
- 2026-12-27T17:11Z checked: ci-wait waits for the attempt that was asked for, and says so when a rerun was never queued
- 2026-12-27T17:11Z Third 'Done when' item not met on purpose: sealing side by side measured slower (disk-bound), reverted. Merges cleanly with main; updates.yml is as main's. Waiting for the coordinator: the full run
- 2026-12-27T17:12Z Sealing's limit on a build runner: the disk, about 220 MB/s written with up to 90 % iowait when two or three images are sealed at once, while memory had 8.9 GB free. Next: after joint-13 is on main, one commit on base/ci-small-2
- 2026-12-27T17:52Z blocked: Built and accepted; waits for the thirteenth joint branch (run 52138384319) to land.
- 2026-12-27T18:42Z base/ci-small-2 pushed (9077d5955): one commit on main plus base/module-ancestor, 36 checks in check-sources (compared by program). Run 52154152190 with [image] [lint] [aarch64] to show the limits on the grown images
- 2026-12-27T19:48Z The new size check stopped its first image: /usr of the arm64 image is 73 MB over its limit.
  - It is meant to be so: the fonts for the first release's languages came with the thirteenth, 206 MB unpacked, and the limits were written from the image before it. They are written anew from an image with the fonts.
- 2026-12-27T20:11Z Run 52154152190: both lint jobs red on size, from noto-fonts 112.5 MB and noto-cjk 93.1 MB (D262). Limits written anew from that run; the growth list now names main's run; base/joint-14 merged in (no new check steps). Pushed for a second reading with [lint] [aarch64]
- 2026-12-27T21:14Z Run 52164882994: lint (x86_64) green with the new limits (and joint-14). lint (aarch64) red on the installer unit test's timing (T2016/T2185), not on size; starting it again with ci-wait --rerun
- 2026-12-27T21:30Z Run 52164882994 green on attempt 2 (ci-wait --rerun): aarch64 /usr 3693 of 3840 MB, packed 1571257923 of 1618000000.
  - Loaded runner: all checks at once average 29 % of 4 processors, peak 93 % for 1 s of 32 (hosted arm64 runner); with the three timed checks held back, 21 %, peak 87 %, 45 s instead of 33.
  - Timed checks: installer unit, rouge-install unit, rouge-update self-test. Held back on Linux (head pushed with [skip ci]; not proven to end the flake).
- 2026-12-27T21:32Z Read and accepted; in the fifteenth joint branch. The size limits caught the fonts' growth on their first run. Putting the seals side by side was slower and is taken back.
- 2026-12-28T01:45Z unblocked
- 2026-12-28T01:45Z reworded item 3 of 'Done when'; it was: The three images are sealed side by side, with the time before and after
- 2026-12-28T01:45Z checked: Sealing the three images side by side is tried, with the time before and after (it was slower, and is taken back)
- 2026-12-28T01:45Z done

## Result

On main with the fifteenth joint branch: the images' size has limits, and ci-wait waits for the attempt that was asked for.
