---
id: T488
title: Can the Settings provider reuse Kit’s React renderer across processes?
status: done
owner: Settings interface agent
area: apps
created: 2026-12-22
updated: 2026-12-22T13:32Z
parent: T398
---

## Goal

The owner, 2026-12-22, answering T398

“I wonder if we should invent a new protocol, or just use react with the same architecture as kit where it’s a different thread anyway, here it would just be a different process. Let me know what the investigation finds.”

Review the actual renderer and message path against hosting native controls from the test provider.

## Done when

- [x] Compare using the Kit transport, sharing the React API and adding a new protocol. Report the smallest experiment and any missing guarantees.

## Log

- 2026-12-22T13:21Z started
- 2026-12-22T13:22Z Kit already serializes commits and events. Its native host also exposes synchronous reads and whole-window operations. It has no isolated provider subtree contract.
- 2026-12-22T13:22Z Reported a persistent React root for the provider and local Kit controls in Settings.
  - A bounded row snapshot per commit would let the trial reuse reconciliation without forwarding whole-window operations. Test a stalled provider, matching revisions and a live update.
  - The bridge and its guarantees are proposals. No build or benchmark ran.
- 2026-12-22T13:22Z checked: Compare using the Kit transport, sharing the React API and adding a new protocol. Report the smallest experiment and any missing guarantees.
- 2026-12-22T13:32Z The comparison is on main in spec 18 (eff878b8). T489 is testing the existing renderer in the provider and T491 is testing package updates.
- 2026-12-22T13:32Z done

## Result

Use a persistent React root and send a small update of row values per commit. Keep input, accessibility and geometry in Settings.

The investigation is in spec 18 at eff878b8. The integration test continues in T489.
