---
id: T2206
title: Files — Preserve an active copy through a partial disk eject
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T21:42Z
parent: T2031
---

## Goal

The T2203 comparison retired old folder visits on a busy result even if Files missed the closing event. An active writer may be the reason that volume is still open. Use the T2041 copy trial to check which holds can be released and where the finished copy is reported.

Use generated operations, the OS example states and a recording copy. No actual disk, service or user file operations. Keep design and shutdown choices open.

## Done when

- [x] Compare an observed closing and a missed closing during a copy. Retire idle readers, preserve the running copy and release each hold once. Check the second volume and a fresh visit to the surviving opening.
- [x] Count dispatches and destination refreshes for completion, error and a new opening at the same path. Check that stale callbacks cannot redirect a refresh or authorize a repeat. Leave a replay and identify what needs a real disk.

## Log

- 2026-12-27T21:34Z started
- 2026-12-27T21:34Z The busy example closes the first volume and leaves the second on its original opening. The two-window model retires the old visits. I will keep the active source item and two parent folders separate from idle holds.
- 2026-12-27T21:36Z Both observed and missed closing retired the old visits without aborting the recording copy. The two parent pins and the borrowed item stayed live through the answer. The first volume closed and Home stayed readable.
  - After a busy result T2041 treated the copy as final with the folder unverified. A separate checked request refreshed the current visit on that same opening once. Neither a changed folder nor a replacement received a refresh.
- 2026-12-27T21:38Z A control that missed closing accepted the older listing and let a Retry press dispatch a second copy after an error. Retiring the visit on the first busy reading prevented both.
  - Treating the writer as idle released its item too early. A late cleanup of all holds on the surviving volume could also release a fresh selection.
- 2026-12-27T21:38Z checked: Compare an observed closing and a missed closing during a copy. Retire idle readers, preserve the running copy and release each hold once. Check the second volume and a fresh visit to the surviving opening.
- 2026-12-27T21:39Z Two guarded replays agreed across 20 cases. Each dispatched one recording copy. All 123 simulated resources closed once and 76 old window callbacks were rejected.
  - One ordinary refresh and four independently checked refreshes reached their intended folders. Errors, changed parents and new openings received none.
  - The replay and its limits are in build/t2206/README.md. Actual media, shared native holds and durability still need a separate check.
- 2026-12-27T21:39Z checked: Count dispatches and destination refreshes for completion, error and a new opening at the same path. Check that stale callbacks cannot redirect a refresh or authorize a repeat. Leave a replay and identify what needs a real disk.
- 2026-12-27T21:42Z I replayed the comparison from main. It matched the saved output across 20 copies, 123 resource releases and 76 rejected callbacks. No refresh reached a replacement.
  - The original queue left the destination unverified after the visit ended. Four refreshes came from an additional read that checked the current opening and parent folder.
  - Kit releases earlier holds throughout the mount in this process. Check cleanup across windows on Linux before relying on the simulated order.
- 2026-12-27T21:42Z done

## Result

In 20 simulations the copy kept its item and both parent folders until it answered. Retiring idle visits once rejected 76 stale callbacks. No refresh reached a replacement. Native holds and physical removal need separate checks.
