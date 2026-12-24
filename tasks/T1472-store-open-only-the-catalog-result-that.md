---
id: T1472
title: Store — Open only the catalog result that still matches
status: in-progress
owner: Store navigation agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:26Z
parent: T508
---

## Goal

T1099 and T1470 found that a search can reorder an app under the pointer or keep returning an obsolete row when the reader changes. Provide the nonvisual handoff from the current search to an inventory page. A press on the wrong source must never open another source’s offer.

## Done when

- [ ] Confirm that a held action uses the exact published listing among the current matches. Check a later source with the same app ID, changed query, reader or language, disabled or retired inventory and unmount. Retain a valid press across a reorder if the same row is still current.
- [ ] Pass only the selected ID and source into the existing inventory contract. Keep Look authoritative for the build. Cover with focused controller checks and verify decisions against the generated replay. Keep visual work, persistence, installs and Back policy separate.

## Log

- 2026-12-24T13:26Z started
- 2026-12-24T13:26Z The Store tree at 2c5582502 is identical to origin/main at d0dbea5d9. I am working on kit/t1472-store-results with the current search and inventory hooks. T1470 supplies the generated reordering and removal cases.
