---
id: T2123
title: Files — Fill visible List details when a tall window returns
status: in-progress
owner: apps-tall-rows
area: apps
created: 2026-12-27
updated: 2026-12-27T16:03Z
parent: T2118
---

## Goal

Kit pointed out that a restored 1,000 pt window shows more than the 24 rows prepared in T2118. Check the first visible labels against the saved window height and the actual row height.

Use a bounded number of requests with one overall 16 ms wait. Use the existing range events after mount. Keep the 100 ms busy indication and the verified visit handoff. Leave the default window and the native frame assertion intact.

## Done when

- [ ] Compare a default, tall and very tall restore. Check descending order, the work bound, a delayed second batch and cancellation. Measure the change on a large generated list.
- [ ] Verify the reviewed change against the shared cache and full Linux checks. Record which visible rows remain outside the bound.

## Log

- 2026-12-27T16:03Z started: Tracing the saved size and the opening metadata wait on the combined T2076 and T2118 Files tree.
