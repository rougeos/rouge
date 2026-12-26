---
id: T1707
title: Store — Distinguish a replacement source from a catalog update offline
status: in-progress
owner: t1448-open-builds
area: os
created: 2026-12-26
updated: 2026-12-26T15:27Z
parent: T1705
---

## Goal

D538 keeps Store search results in SQLite. T1705 found two different local catalogs with identical generated List replies. The catalog path and asked time can match across replacement. Watch covers jobs and settings. T1448 covers running builds.

The Store needs to know whether a source is still enabled and is the same one that supplied a saved result, and whether its local catalog changed. It needs a way to learn of a change while open, including after a lost connection. Keep the current build check for Install separate.

## Done when

- [ ] Identify or provide the smallest supported offline check on launch and on a change. Cover disable, removal and replacement under the same name, and a catalog refresh without a source change. Report when continuity cannot be established.
- [ ] Exercise two sources, equal names and timestamps across replacement, and a change during the initial read or a reconnect. Keep unchanged sources usable. Give Kit and Apps the consumer example and the cost of watching.

## Log

- 2026-12-26T15:27Z started
- 2026-12-26T15:27Z assigned: t1448-open-builds
