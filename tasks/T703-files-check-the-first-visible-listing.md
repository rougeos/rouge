---
id: T703
title: Files — Check the first visible listing after Kit changed when windows appear
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T09:56Z
parent: T589
---

## Goal

T589 saw an empty list on the first presentation of 35 of 36 cold launches. Repeat the Files measurement on main with Kit T590 and generated folders.

Verify the first presented frame and the changed listing after a windowless reopen. Keep the approved design and folder validation intact.

## Done when

- [x] Identify the tested app, Kit and renderer revisions. Use a clean install and a private headless Linux session.
- [x] Measure cold Home and named folder launches, then reopen after renaming an item. Report which first presentations include the correct rows.
- [x] Compare with T589 and tell Kit whether the app needs a change. Separate software rendering from any claim about a physical display.

## Log

- 2026-12-23T09:41Z started
- 2026-12-23T09:41Z Using origin/main 62a80091b with T590 at 366af2e78. Checking production inputs for the private arm64 Linux measurement before any build.
- 2026-12-23T09:44Z The cached Linux modules predate the renderer update to 0a1cf38f6. Preparing a private Cargo cache and reusing the compiled dependencies for a matching production build under the shared lock.
- 2026-12-23T09:45Z Verified that Kit in 2eda27a39 and 62a80091b is identical. Use the Files app from 2eda27a39 for the measurement so it includes the filesystem package import from T635. One matching native build covers both revisions.
- 2026-12-23T09:46Z Kit is byte-identical at 62a80091b and the newer main 2eda27a39, which adds the Files T635 import. Using the complete 2eda27a39 application and lockfile for measurement. The production Linux arm64 build started at 09:45 UTC under the shared lock with the locally available renderer tag.
- 2026-12-23T09:47Z Clean offline Linux npm ci on the 2eda27a39 archive succeeded. Files built at 331 KiB with the updated filesystem import. Verified manifest, source and lock inputs against that commit. Native release compilation is still in progress after two minutes.
- 2026-12-23T09:48Z At 09:48 UTC the release build has spent three minutes compiling dependencies on arm64. The earlier native build took 3m34s. The current build started immediately under the shared lock. I will review at 09:59 UTC if it is still running. Both measurement and independent trace-reading scripts are staged under the isolated worktree’s build/t703 directory.
- 2026-12-23T09:52Z The native release build reached the final host compiler. The updated pin and default features are compiling locally with no remote job or additional native build. The earlier cached build time has been exceeded.
- 2026-12-23T09:53Z The production native build finished at 09:52:39 UTC in 7m20s plus setup. Verified its loaded path, SHA-256, the unchanged Kit tree 8134a0cc8 and renderer 0a1cf38f6 in a private arm64 Sway session. The excluded pilot showed both rows and the list first in all four cases. Starting the 12 alternating Home and Work rounds.
- 2026-12-23T09:53Z checked: Identify the tested app, Kit and renderer revisions. Use a clean install and a private headless Linux session.
- 2026-12-23T09:53Z The first confirmed presentation contained the list and both correct rows on 12/12 cold Home and 12/12 cold Work launches. All 24 windowless reopens first showed the renamed item. Settled order, saved folder, empty selection, new window key and original process matched every time.
  - A second pass paired the raw frame sequences and keys with presentation times. It excluded one null time in each sample. Every cold trace has a held frame. From the first recorded correct keys to presentation the median was 2.04 ms cold and 1.31 ms on reopen.
- 2026-12-23T09:53Z checked: Measure cold Home and named folder launches, then reopen after renaming an item. Report which first presentations include the correct rows.
- 2026-12-23T09:53Z T589 found 35/36 cold starts presented before the correct rows, with a median gap around 45 ms. Here all 48 gaps are zero. Reopens stayed correct. Sent Kit and Apps the evidence in #4764. No Files change indicated for this issue.
  - From CLI launch to feedback receipt, median and maximum were 165.33/272.47 ms for cold Home and 135.85/235.83 ms for cold Work. Reopen was 82.49/145.10 ms and 73.70/135.46 ms respectively. These include buffering, polling and scheduling on a shared host at nice 15.
  - Headless Sway, arm64 and CPU rendering only. This measures the list and row keys. Pixel opacity, physical GPU and installed desktop activation remain outside the trial. Evidence and recipe in build/worktrees/apps-t703-first/build/t703.
- 2026-12-23T09:53Z checked: Compare with T589 and tell Kit whether the app needs a change. Separate software rendering from any claim about a physical display.
- 2026-12-23T09:56Z Rechecked the six input and binary hashes, the Kit and Files trees and the lockfile. Recomputed the summary and independently matched the first confirmed presentation to the exact expected rows before and after each rename.
  - All four groups passed 12 of 12. The zero gap measures the wait for rows after the first frame appears. Launch time in the image is tracked separately in T704.
- 2026-12-23T09:56Z done

## Result

On headless arm64 Linux, the first visible Files frame contained the right rows in 24 of 24 cold launches and 24 of 24 reopens after a rename. Kit T590 resolved the empty first listing in this trial.
