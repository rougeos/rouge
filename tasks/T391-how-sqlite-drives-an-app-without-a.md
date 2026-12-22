---
id: T391
title: How SQLite drives an app without a second copy of its state
status: done
owner: reactive data research agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:36Z
parent: T118
---

## Goal

Check the reference architecture against D41, spec 10 and the current framework. Trace a read, an edit and a database upgrade. Keep implementation details from the reference private.

## Done when

- [x] Trace the read and write paths, including transaction boundaries, invalidation and temporary UI state.
- [x] Report the reusable principles and differences from the existing spec to the coordinator.

## Log

- 2026-12-22T03:30Z started: Checking the written requirements against a concrete edit and upgrade.
- 2026-12-22T03:31Z Traced a saved preference from input to storage and back to the UI. Checked when an invalid edit is discarded and when a write triggers a refresh.
- 2026-12-22T03:31Z checked: Trace the read and write paths, including transaction boundaries, invalidation and temporary UI state.
- 2026-12-22T03:31Z Reviewed the upgrade path and compared the refresh rules with the framework. Sent findings and suggested checks privately to the coordinator. Source review only.
- 2026-12-22T03:31Z checked: Report the reusable principles and differences from the existing spec to the coordinator.
- 2026-12-22T03:32Z The owner, 2026-12-21, on the architecture for most apps
  - “a reactive UI that directly listens to a SQLite db so that we don't need to maintain a different copy of the state in memory.”
- 2026-12-22T03:33Z The coordinator verified the edit and migration paths against source. Spec 10 now separates the reference behavior from what Kit supports and explains which state belongs in a draft.
- 2026-12-22T03:34Z The owner, 2026-12-21
  - “The sync part is really important, as it gives UI apps a much better feel when everything updates in a single cycle after a click.”
  - The next render must include a local commit synchronously. Identical concurrent live reads should be deduplicated automatically.
- 2026-12-22T03:35Z The owner confirmed on 2026-12-21 that we own the reference implementation and can reuse its code directly. The Kit coordinator has the handoff for the query cache and synchronous refresh (T393, T394, T396).
- 2026-12-22T03:36Z The owner, 2026-12-21, on reusing code from the reference app
  - “We are the owners of that program, and can pull as much as we want from it.”
- 2026-12-22T03:36Z done

## Result

The reference edit and upgrade paths were traced and reviewed. Spec 10 and D70 now require the first render after a local commit to include all affected results, with automatic sharing of identical reads. Landed in 23636147.

Kit accepted T393, T394 and T396. Those checks and fixes remain with Kit. This review inspected sources only and copied no implementation.
