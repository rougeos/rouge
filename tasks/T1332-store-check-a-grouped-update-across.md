---
id: T1332
title: Store — Check a grouped update across multiple windows and interrupted replies
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:19Z
parent: T851
---

## Goal

The service accepts UpdateAll. Its shared runtime job may succeed while individual updates fail. T1256 compared readings and T1273 covers a single selected app. Use the combined Store and Kit on generated replies to test what an Updates page can safely start and report.

Follow a second press in a different window, an automatic update already running, a lost reply, cancellation and an unrelated job. Preserve the app page and local progress when changing pages. No interface design or real job.

## Done when

- [x] Compare the current action and job controllers against a private example with the real Kit spelling and request shape. Count requests, watches, stale results and inventory refreshes. Record the smallest change needed and any unknowns.
- [x] Replay a quiet success, partial failure, absence and reconnect with both reply orders. Verify no automatic repeat or mistaken cancellation. Separate implementation and product decisions.

## Log

- 2026-12-24T08:13Z started
- 2026-12-24T08:14Z The shared Store source already decodes updateAll, shared work and individual failures. Current actions target selected apps and their Cancel is specific to Install.
  - An explicit UpdateAll during an automatic sweep can claim the same job and its parts for the person. Testing that case separately from passively following the current sweep.
- 2026-12-24T08:16Z With independent current single-app action owners, two windows sent two Update calls before any reply despite sharing one Watch. In the private group trial three callbacks sent one UpdateAll even when the initiating reader closed.
  - Both reply orders passed for quiet completion and shared success with two app failures. The open app kept its own progress through navigation. Its visible error disappeared when the service stopped returning that row.
- 2026-12-24T08:18Z Both replay runs passed 24 cases on 70df137b5. Each healthy session held one followed Watch. A late cancellation reply could not alter completion. A missing receipt remained unconfirmed after a fresh Watch and never enabled cancellation or an automatic second UpdateAll.
  - The first private example repeated List when reconnect already showed the finished job before the receipt. Remembering which group that read covered reduced five List calls to four. An update that actually finished later still caused the necessary additional read.
- 2026-12-24T08:18Z Recommended one group action owner across windows using the existing Watch. Cancel only the acknowledged active group. The service does not identify which app rows belong to a group.
  - Following an automatic sweep used zero writes. An explicit request can adopt it and its parts, which needs a product choice. The coordinator has both replay results and the source review.
- 2026-12-24T08:18Z checked: Compare the current action and job controllers against a private example with the real Kit spelling and request shape. Count requests, watches, stale results and inventory refreshes. Record the smallest change needed and any unknowns.
- 2026-12-24T08:18Z checked: Replay a quiet success, partial failure, absence and reconnect with both reply orders. Verify no automatic repeat or mistaken cancellation. Separate implementation and product decisions.
- 2026-12-24T08:19Z I verified the inputs and repeated the 24 cases. The Store can request the group once and watch it without claiming other jobs. A known group result cannot stand in for the individual results.
- 2026-12-24T08:19Z done

## Result

Two independent controllers could submit two requests. A shared owner sent just one. A lost reply never authorized cancellation. A group could finish successfully with two individual app failures. The comparison used generated replies only.
