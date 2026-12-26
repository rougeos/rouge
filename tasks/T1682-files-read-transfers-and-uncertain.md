---
id: T1682
title: Files — Read transfers and uncertain outcomes from the shared database
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T14:06Z
parent: T881
---

## Goal

After T1637, the engine writes progress and results, but the window controller still starts with the in-memory queue. Have every window read the same committed requests, progress and outcomes, including transfers from an earlier session. Keep the active speed measurement and live controls tied to the right attempt.

D529 keeps the source and destination for a transfer whose outcome needs checking. Distinguish unstarted, uncertain and answered requests. Prior sessions are evidence only. No automatic resume or changes to the presentation in T797.

## Done when

- [ ] Two windows read the same committed progress and result. A grouping change, rollback, failed status write or stale command cannot make either window report a false success or change the wrong attempt.
- [ ] Restart after each state and preserve both exact locations. Do not replay a transfer or expose actions on an uncertain request. Keep existing speed, cancellation, conflict, Quit and multiple-reader checks. Verify both Linux architectures.

## Log

- 2026-12-26T14:05Z started
- 2026-12-26T14:06Z Proposed reading for review. One source per queue subscribes to the committed request list and the existing meter and control updates. Matching live attempts retain their action identities. A separate immutable evidence list preserves the original request, both folder keys, target name, saved progress and result for unstarted, uncertain and answered rows without live authority.
  - If a completion write fails the durable claim stays uncertain, even if the producer reported success. Memoize decoded fields by their saved values to avoid reparsing old results on each progress sample. No schema or presentation changes.
