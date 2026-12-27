---
id: T2232
title: Software — Keep a returning catalog when an old removal finishes late
status: queued
owner: apps-catalog-retire
area: apps
created: 2026-12-27
updated: 2026-12-27T22:30Z
parent: T508
---

## Goal

In T2188 a listing and its completion record were retired together. A source can return while a request to retire its old listings is still waiting. Exercise that ordering with two searches on the same shared writer.

Try the same source address and a changed address under the same name. Use generated catalogs and an unaffected comparison source. Keep the existing access and installed check in T2069 separate.

## Done when

- [ ] Trace a removal from a complete inventory through a delayed write and a newer publication. Compare the rows, completion records, XML reads and current actions on return and reopen. Include a partial or failed inventory.
- [ ] Reproduce any loss and compare the smallest guard in the private importer. Show which ordering is possible in the current code. Supply a repeatable case and its limits.
