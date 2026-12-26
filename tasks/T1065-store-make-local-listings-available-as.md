---
id: T1065
title: Store — Make local listings available as each source finishes
status: done
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T508
---

## Goal

Connect the current Store inventory to local listings and search. A slow or missing catalog must not hide results from another source. Keep each page and icon associated with the source that supplied its records.

Use an injected reader for now. The package choice in T1003 and keeping an index across launches in T892 are still open.

## Done when

- [x] Load enabled catalogs with bounded concurrency. Keep a failed or missing source distinct from a successful empty one. Publish complete sources in inventory order without waiting for all sources.
- [x] Keep the selected offer and search tied to the current inventory. Reject late replies during refresh or after unmount, including a replacement with the same name, path and time. Avoid reads for changes of query or selection alone.
- [x] Exercise simultaneous sources, failure, cancellation and replacement through the real controller. Check types, structure and Store tests. Verify both Linux targets and land with Kit.

## Log

- 2026-12-23T21:41Z started
- 2026-12-23T21:41Z The existing matcher keys listings by the exact source object and search by inventory. Preparing a controller that publishes complete sources in inventory order, retires each read on replacement and keeps draining reads within the same two slots.
- 2026-12-23T21:43Z Ready for review at b39f747bc3fe on joint 0658efee2. The new Store controller has two reader slots across changes. Query and selection reuse the prepared search. The reader owns any files until cancellation and dependent reads drain.
  - Linux arm64 passed all 40 Store tests, scoped types, controller structure and whitespace. Five added tests cover simultaneous reads, missing versus empty and failed data, source and icon matching, late delivery, replacement and shutdown. Inputs were generated and no service or disk reader was attached.
- 2026-12-23T21:43Z checked: Load enabled catalogs with bounded concurrency. Keep a failed or missing source distinct from a successful empty one. Publish complete sources in inventory order without waiting for all sources.
- 2026-12-23T21:43Z checked: Keep the selected offer and search tied to the current inventory. Reject late replies during refresh or after unmount, including a replacement with the same name, path and time. Avoid reads for changes of query or selection alone.
- 2026-12-23T21:43Z blocked: Waiting for Apps review, both Linux targets and landing with Kit.
- 2026-12-23T21:44Z started
- 2026-12-23T21:44Z unblocked: Apps reviewed and independently verified the two-file patch. Signing locally for combined Kit checks.
- 2026-12-23T21:44Z Signed locally as ebe5bdcb3a21f7314cb13ec9b184efe5595a8c40 on parent 0658efee2. Verified SSH signature, exact approved two-file diff and clean worktree. No push.
- 2026-12-23T21:44Z blocked: Waiting for Kit combined checks on both Linux architectures and landing.
- 2026-12-23T21:46Z Reviewed the two files and repeated all 40 Store checks, scoped types and structure on arm64. Verified signature, parent and patch hash b39f747bc3fe on ebe5bdcb3. Sent to Kit for combined verification. The reader is injected, with the parser and installed access separate.
- 2026-12-23T21:59Z Compared the Store in the combined Kit tree at d8026bdf7 with the signed ebe5bdcb3. They match. Full checks on both architectures remain ahead.
- 2026-12-23T23:18Z On main in 671fd5394. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 40 Store tests passed on each Linux target in jobs 158994356154 and 159013598321.
- 2026-12-23T23:18Z checked: Exercise simultaneous sources, failure, cancellation and replacement through the real controller. Check types, structure and Store tests. Verify both Linux targets and land with Kit.
- 2026-12-23T23:18Z done

## Result

The Store publishes each complete catalog in inventory order. Refresh retires earlier results and keeps concurrent reads bounded. These checks used an injected reader.
