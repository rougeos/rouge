---
id: T138
title: Build run follow-ups: the freedesktop-sdk entry saved again when it grows, a retry for crate downloads, a waiting helper
status: done
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T09:00Z
---

## Goal

Three things left by the build-run work (T084) so that a run stays at about 40 minutes and does not fail for reasons that are not ours.

## Done when

- [x] The entry holding every freedesktop-sdk artifact used is saved again when a run pulled something new (today it is saved once per pin, and later additions are pulled in every run)
- [x] A crate download that fails is tried again before the build fails (run 50210484107 failed on one download in the graphics test client; the plugin returns nothing on a failed download)
- [x] A waiting helper in os/tools that keeps the shared API rule (one call per pass, no sooner than every two minutes, a failed call means not known), and a page of OS CI notes that names it

## Log

- 2026-12-18T05:46Z started
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
- 2026-12-18T05:51Z Measured from main runs 50221684577 and 50229568344: without an fdsdk-all entry for the pin the x86_64 build pulled 387 freedesktop-sdk artifacts in about 5.1 min (04:39:52 to 04:45:00);
  - with it, 0 (x86_64) and 1 (aarch64, 0 s). The gap costs about 0.8 s per artifact a change starts to use; a save costs export 91-153 s plus upload 60-73 s.
- 2026-12-18T05:51Z Run 50210484107's crate failure is not a network error: cargo2's download_file returns (None, None, None) on a 304 Not Modified;
  - test/anvil.bst and test/gfx-client.bst fetch the same crates side by side into one mirror, anvil stored slab's ETag just before gfx-client asked, gfx-client sent If-None-Match, got 304, and sha256sum(None) raised a TypeError (BUG, not a SourceError), which network-retries: 4 does not retry.
  - A second attempt finds the crate mirrored and skips it.
- 2026-12-18T05:59Z Retry proven locally (rouge-base, through build/locks/heavy):
  - os/tools/bst-fetch-retry around 'bst source fetch rouge/layerkeep.bst' with the container's network cut on the first attempt only:
  - attempt 1 failed (BuildStream's network-retries: 4 tried four times in the same second, then 'Fetch Queue: failed 1'), the wrapper warned and ran again, attempt 2 downloaded the 21 crates,
  - exit 0. The trigger is the pipeline summary (fetch failed >= 1, build failed 0), checked against the failed run 50210484107 (matches) and three green image jobs (no match);
  - fake-command tests: fetch failing once retried and passes, always failing stops after 3, build failure not retried.
- 2026-12-18T06:02Z Pushed 659a47df to base/ci-followups (fdsdk-all resave on main, bst-fetch-retry in the build step, os/tools/ci-wait, os/docs/ci.md); waiting for its base run with ci-wait.
- 2026-12-18T06:59Z Branch run 50236757943 (659a47df) green, 56.2 min (integrity product 34.9 min, not touched here; image jobs 20.6 and 13.2).
  - Decide step on the branch: restored fdsdk-all-ARCH-d80a511ccf6fdd8594ed (the plain first entry, via the second restore key), pulled_elements=0 on both, fdsdk_all_save=none;
  - no fdsdk-all entry saved on the branch. aarch64's one pull (cryptsetup, 0 s) was a ref the restored entry already holds, so not counted.
  - Build ran through bst-fetch-retry with no fetch failure, so the retry path was not exercised in CI (proven locally). The resave and the -run- save path run on main only: not proven.
  - Finished; for the coordinator's review.
- 2026-12-18T07:00Z Branch read by the coordinator (659a47df, run 50236757943 green). The retry tool, the waiting helper and the notes page are accepted.
  - Not merged yet: the save-again path has new logic (the key list from bst show) and has never run;
  - on main it would first fire at an unpredictable later date, and a wrong list would replace the complete entry by an incomplete one and make every main run pull and save again.
  - Sent back to prove it: a local comparison of the key list with the refs on disk, then a forced save on the branch and a second run that must pull nothing, plus a guard that refuses to save a list much shorter than what was restored.
  - Also seen in that run: the product test job took 34.9 min instead of about 14 (sealing 771 s, install 519 s, loading 435 s: every step slow, so a slow runner, not our change);
  - noted, to watch if it happens again. Two things outside this task, for later: kernel.yml's cache key no longer matches base.yml's, and repro.yml does not use the retry
- 2026-12-18T07:01Z Coordinator asked to prove the save-again path before merge.
  - Local check (rouge-base, through heavy, build/bst-cache, aarch64, kernel rouge): bst show --deps all on the three targets lists 753 freedesktop-sdk keys;
  - the cache holds 536 freedesktop-sdk ref files = 268 artifacts.
  - All 268 artifacts are listed, each listed key on disk is a ref file named with the artifact's strong key, no listed key is missing as a file while its artifact exists;
  - the 268 ref files not listed are the weak-key refs of those same artifacts, which own-cache.py copies with them (it walks every ref and matches the artifact's strong key).
  - A strict build (BuildStream's default, ours) looks artifacts up by strong key; weak-key refs serve only non-strict builds.
- 2026-12-18T07:22Z Proof run 1, 50244675792 (e8c2c241, forced save again; cancelled after both image jobs ended): restored main's plain entries, 0 elements pulled, mode resave;
  - bst show listed 605 (aarch64) and 601 (x86_64) freedesktop-sdk keys; exported 391 and 387 artifacts, 782 and 774 refs, exactly the refs restored (guard: 100 %);
  - raw 12.48 GB and 10.25 GB (x86_64 byte-identical in size to main's first export, 10,247,684,503 B); saved and checked: 4.18 GB and 4.29 GB against main's 4.18 GB and 4.29 GB.
  - Temporary commit reverted, pushed for run 2.
- 2026-12-18T07:48Z Proof run 2, 50247625306 (5d448cf3, temporary commit reverted):
  - 0 elements pulled on both, save none, BUT it restored main's plain fdsdk-all-ARCH-<pin> entries, not the branch's run-named ones:
  - with the plain key listed as a restore key GitHub preferred its exact match to the '-run-' prefix of the first line.
  - On main that would have ignored every save again while the plain entry existed.
  - Fixed (plain key dropped from restore-keys; fallback fdsdk-all-ARCH- still finds the plain entry when no run-named one exists); pushed for run 3, which must restore the branch's run-named entry.
- 2026-12-18T08:08Z Proof run 3, 50251237677 (c45ba93d, final state; cancelled after both image jobs ended):
  - restored the branch's run-named entries fdsdk-all-ARCH-<pin>-run-50244675792-1 (774 and 782 refs imported), 0 elements pulled on both, save none (aarch64's Pull Queue shows 1, cryptsetup in 0 s, a ref the entry already holds, as on main).
  - After the cancels the branch's entries are all full size (own entries 0.91 and 1.05 GB, nothing empty); its two fdsdk-all entries deleted.
  - Final state c45ba93d on base/ci-followups (temporary commit reverted in 5d448cf3). Finished; for the coordinator's review.
- 2026-12-18T08:09Z checked: The entry holding every freedesktop-sdk artifact used is saved again when a run pulled something new (today it is saved once per pin, and later additions are pulled in every run)
- 2026-12-18T08:09Z checked: A crate download that fails is tried again before the build fails (run 50210484107 failed on one download in the graphics test client; the plugin returns nothing on a failed download)
- 2026-12-18T08:09Z checked: A waiting helper in os/tools that keeps the shared API rule (one call per pass, no sooner than every two minutes, a failed call means not known), and a page of OS CI notes that names it
- 2026-12-18T08:09Z Proof read by the coordinator and merged into main (6d2e68df). The forced save on the branch (run 50244675792) wrote entries equal to main's (782 and 774 ref files, 4.18 and 4.29 GB);
  - the first restore test (50247625306) showed a real fault: with the plain key among the restore keys GitHub restored the first entry by exact match, so on main every later save would have been ignored;
  - fixed, and run 50251237677 restored the new entries and pulled nothing on both architectures. The guard (no save under 90 % of what was restored) has not been seen to trip.
  - Spec 08 section 4.4 and AGENTS.md updated. Branch, worktree and cache entries deleted.
  - Done once main's own run with these changes is read
- 2026-12-18T09:00Z Main's run with these changes (50254138052, 6d2e68df) read by the coordinator: every job green, 49.9 min; the build step ran through the retry tool with no retry needed
- 2026-12-18T09:00Z done
