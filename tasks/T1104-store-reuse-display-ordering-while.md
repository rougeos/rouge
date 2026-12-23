---
id: T1104
title: Store — Reuse display ordering while catalogs arrive
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:17Z
parent: T508
---

## Goal

In T1101 the Store rebuilt the full display order every time another catalog arrived. On an isolated copy compare a stable merge of completed sources against the current sort. Keep original listing objects, query order, language and inventory lifetime. Do not move sorting onto the first user query.

Start with a local comparison on generated catalogs. Review the results before proposing any production change.

## Done when

- [ ] Compare the timing of first, last and cumulative publications and queries on the T1101 input sets, alternating baseline and candidate. Count retained rows and storage. Include one and two sources as well as eight, and preordered inputs.
- [ ] Show identical listing references and ordering after each arrival across duplicate IDs, equal names, late sources and current inventory replacements. Give a measured recommendation and review tradeoffs.

## Log

- 2026-12-23T23:17Z started
