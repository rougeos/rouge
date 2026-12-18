---
id: T138
title: Build run follow-ups: the freedesktop-sdk entry saved again when it grows, a retry for crate downloads, a waiting helper
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T06:02Z
---

## Goal

Three things left by the build-run work (T084) so that a run stays at about 40 minutes and does not fail for reasons that are not ours.

## Done when

- [ ] The entry holding every freedesktop-sdk artifact used is saved again when a run pulled something new (today it is saved once per pin, and later additions are pulled in every run)
- [ ] A crate download that fails is tried again before the build fails (run 50210484107 failed on one download in the graphics test client; the plugin returns nothing on a failed download)
- [ ] A waiting helper in os/tools that keeps the shared API rule (one call per pass, no sooner than every two minutes, a failed call means not known), and a page of OS CI notes that names it

## Log

- 2026-12-18T05:46Z started
- 2026-12-18T05:46Z Handed to an agent by the coordinator (brief names the task; own worktree and branch, never main)
- 2026-12-18T05:51Z Measured from main runs 50221684577 and 50229568344: without an fdsdk-all entry for the pin the x86_64 build pulled 387 freedesktop-sdk artifacts in about 5.1 min (04:39:52 to 04:45:00); with it, 0 (x86_64) and 1 (aarch64, 0 s). The gap costs about 0.8 s per artifact a change starts to use; a save costs export 91-153 s plus upload 60-73 s.
- 2026-12-18T05:51Z Run 50210484107's crate failure is not a network error: cargo2's download_file returns (None, None, None) on a 304 Not Modified; test/anvil.bst and test/gfx-client.bst fetch the same crates side by side into one mirror, anvil stored slab's ETag just before gfx-client asked, gfx-client sent If-None-Match, got 304, and sha256sum(None) raised a TypeError (BUG, not a SourceError), which network-retries: 4 does not retry. A second attempt finds the crate mirrored and skips it.
- 2026-12-18T05:59Z Retry proven locally (rouge-base, through build/locks/heavy): os/tools/bst-fetch-retry around 'bst source fetch rouge/layerkeep.bst' with the container's network cut on the first attempt only: attempt 1 failed (BuildStream's network-retries: 4 tried four times in the same second, then 'Fetch Queue: failed 1'), the wrapper warned and ran again, attempt 2 downloaded the 21 crates, exit 0. The trigger is the pipeline summary (fetch failed >= 1, build failed 0), checked against the failed run 50210484107 (matches) and three green image jobs (no match); fake-command tests: fetch failing once retried and passes, always failing stops after 3, build failure not retried.
- 2026-12-18T06:02Z Pushed 659a47df to base/ci-followups (fdsdk-all resave on main, bst-fetch-retry in the build step, os/tools/ci-wait, os/docs/ci.md); waiting for its base run with ci-wait.
