---
id: T1099
title: Store — Keep a search result tied to its source as catalogs arrive
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:08Z
parent: T508
---

## Goal

A second catalog can arrive while someone is opening a result from the first. Two sources may offer the same ID. Use the real listing, inventory and catalog controllers with generated local catalogs and a controlled Look to establish whether an older result can open the wrong page.

Compare a late addition with a retired catalog for the same inventory. Keep the design in T508, the service in T807 and actual installs in T851.

## Done when

- [ ] Hold a row action through a late source, a query change, a same-path reader replacement and a new inventory. Check which entry, icon, branch and Look answer the page can use, including a duplicate ID in two sources.
- [ ] Distinguish a real stale result in the existing controllers from hypothetical UI wiring. Report a repeatable case or the minimum safe handoff including when the offered branch differs. Keep live services and UI out of this trial.

## Log

- 2026-12-23T23:08Z started
