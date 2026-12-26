---
id: T1798
title: Store — Keep a disputed listing out of Install and its result
status: queued
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:22Z
parent: T1766
---

## Goal

T1793 found that two search windows can read different suppliers for the same name while Watch has no current mark. An older response could restore a listing after another window hid it.

Try the corrected search with T1768’s page checks and T1777’s completed jobs on generated data. Check an open page and a recently completed Install during the same disagreement. No service or UI changes.

## Done when

- [ ] Exercise the two orders of requests and replies with both readers. Check a retained selection, an old Install action, the original job result and an unaffected source. Record whether a fresh reading resolves the disagreement without automatic retries.
- [ ] Report any difference between what Search, the open page and the completed job allow, with reproducible evidence and a bounded private correction if needed. Keep the actual installation and service verification in T1766.
