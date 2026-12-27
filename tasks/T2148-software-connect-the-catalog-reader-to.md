---
id: T2148
title: Software — Connect the catalog reader to the shared index writer
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:23Z
parent: T2069
---

## Goal

Replace the private publication code in T2106 with the T2142 writer. Give the importer ownership of a single read from its start until publication and keep the last complete catalog through interruption.

Use generated input and private scratch only. T2069 still checks the packaged app.

## Done when

- [ ] Two readers agree through a canceled import, a truncated stream, a write failure and a complete import. A complete empty catalog clears only its own key.
- [ ] With the same source key retired and reused, an old answer cannot publish or cancel the new import. Supply a replay, the small integration change and remaining installed checks.

## Log

- 2026-12-27T17:23Z started
