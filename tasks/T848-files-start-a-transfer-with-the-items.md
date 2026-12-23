---
id: T848
title: Files — Start a transfer with the items and folders the person saw
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:07Z
parent: T814
---

## Goal

Connect the live folder cache to the shared transfer queue in T814 and T846. Capture the original entry and both directory identities from the displayed listings. If they change while preparing a transfer, report that before enqueueing anything.

Keep this work independent of the transfer windows, explicit Quit and cross-volume deletion. Use generated folders only. Leave live move commands unavailable during the T834 review.

## Done when

- [ ] A matching selection starts one job. A stale listing, replacement, changed parent or unavailable identity starts none. Preserve non-text names.
- [ ] Measure the work for one selection in a large folder. Verify controlled cases and both native Linux targets before landing.

## Log

- 2026-12-23T14:06Z started: Reviewing T785 and T819 identity checks and preparing one Files cache handoff to the transfer queue. No live command or UI change.
- 2026-12-23T14:07Z Signed local 2c5d55b17 combines the transfer queue with 6a20e117e. Reusing folderIndex for the displayed row and the existing pinFolder and currentStamp checks from T785 and T819. The bridge accepts both displayed snapshots and an abort signal for a superseded selection. No binding will be returned to a view.
