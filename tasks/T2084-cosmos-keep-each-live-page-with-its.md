---
id: T2084
title: Cosmos — Keep each live page with its profile when the active profile changes
status: queued
owner: apps-cosmos-pages
area: apps
created: 2026-12-27
updated: 2026-12-27T14:12Z
parent: T503
---

## Goal

Prepare the browser’s page ownership model alongside Kit T1658. The same site can be open in Personal and Studio. A late title, committed address or new page from one profile must stay with the tab that started it.

Use a private, nonvisual model with simulated pages and generated data. The T2058 design, the choice of Favorite behavior in T2064 and real navigation in T503 stay separate.

## Done when

- [ ] Try switching profiles between a request and its response, closing and reopening an identically named tab, and a new page requested from a background tab. Keep both histories distinct.
- [ ] Show the Kit calls the model would need, how a tab releases its page exactly once and which parts still need the engine. Use no live browsing or saved browsing data.
