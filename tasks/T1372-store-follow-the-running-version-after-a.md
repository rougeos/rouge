---
id: T1372
title: Store — Follow the running version after a staged update and a normal restart
status: done
owner: Store agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:54Z
parent: T851
---

## Goal

After an update completes, the old build can still be running. Close the last copy and reopen the new one while the Store page stays visible. T1273 verified the result of a new inventory. Check what prompts that reading if Watch has the same jobs throughout.

Use generated service and desktop inputs with the current mounted controllers. Compare the local inventory with page state on exit, restart, focus and re-entry. Exercise a second running copy. Keep the network, real installs and live session untouched.

## Done when

- [x] Trace running builds and the restart indication separately from the completed job. Check what List, Access and Look calls occur, with and without the page selected.
- [x] Give the smallest repeatable example and the least additional local work needed if the page stays stale. Identify any Kit need without choosing a new polling policy or changing the design.

## Log

- 2026-12-24T09:46Z started
- 2026-12-24T09:46Z The Store reads running builds and the current restart flag from List. The job retains its own completion flag. useStoreJobs suppresses duplicate Watch snapshots. No Store controller subscribes to desktop starts and exits or receives window focus.
  - Mounting the inventory and action owner beside a generated apps.runs reader. I will compare a focus-only rerender, a return visit and rereadLocal with the page open or absent.
- 2026-12-24T09:48Z After the post-update List had settled, closing one or both old copies and starting the new build triggered zero Store reads. The page still had needsRestart true and isStale false. A same-controller visit requested Access and sometimes Look, without a List. A manual rereadLocal corrected both the count and restart flag.
  - A different case refreshed on return when the job itself completed off-page, with an extra early Access. Measuring that sequence and a local hint delivered before and after the inventory catches up.
- 2026-12-24T09:49Z 24 generated cases passed twice. A selected local reread used one List and Access, a hidden one only List. Returning to a catalog page used Look and Access without updating the inventory. A job that finished off-page did trigger a deferred local read on return.
  - A single desktop hint corrected the page when the new build was already observable. An early hint could still read the old state and no identical Watch corrected it. Keep the local check available. An automatic guarantee would need an invalidation tied to current open builds or a separate recheck decision.
  - Replay with bash build/t1372/replay. The report distinguishes a parent rerender from native focus. No service, account, network or design was touched.
- 2026-12-24T09:49Z checked: Trace running builds and the restart indication separately from the completed job. Check what List, Access and Look calls occur, with and without the page selected.
- 2026-12-24T09:49Z checked: Give the smallest repeatable example and the least additional local work needed if the page stays stale. Identify any Kit need without choosing a new polling policy or changing the design.
- 2026-12-24T09:54Z Replayed all 24 cases on the reviewed controllers. The results matched, including the early launch report that still saw the old build. T1375 will recheck when someone revisits a page with a restart outstanding. A visible page without another local read still reports only the last observed build.
- 2026-12-24T09:54Z done

## Result

Store could still request a restart after the updated app opened. A local inventory and permissions check corrected the page without a network lookup. A launch report could arrive too early.

All 24 controlled cases repeated. T1375 covers a return visit. No installed timing or native focus was measured.
