---
id: T1206
title: Files — Check access to Home when saving the first window fails
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:44Z
parent: T856
---

## Goal

A person may need Files to make room in a full Home. T1203 checked transfers and T1205 covers Close. Check what the person can still reach when Files cannot save the first window.

Use generated data and a bounded SQLite fixture. Compare a full database with a writer holding a lock. Identify an existing way back if there is one. Do not choose a new recovery policy or change a screen.

## Done when

- [ ] Follow a fresh Activate, a saved key and a request for a specific folder through the real Files startup controller. Record what opens, what remains on disk and whether other work survives.
- [ ] Restore writes and try an explicit launch again. Check that an abandoned request cannot run on its own. Give a replay, the smallest remedy if needed and any decision that belongs to the owner.

## Log

- 2026-12-24T03:44Z started
- 2026-12-24T03:44Z Replaying first launch and cold database initialization at f2de64562 plus the T1205 candidate. A second SQLite writer or a page limit affects only a generated database. I will separate inability to initialize the database from a refused first window insert.
