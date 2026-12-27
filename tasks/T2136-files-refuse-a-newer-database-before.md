---
id: T2136
title: Files — Refuse a newer database before changing its journal
status: queued
owner: apps-files-version
area: apps
created: 2026-12-27
updated: 2026-12-27T16:51Z
parent: T1207
---

## Goal

Repeat the T2099 rollback case with Kit’s T2102 candidate. Try a private caller change against generated Files databases. Keep the version check in the schema transaction.

Exercise the existing data path only. No adoption of the reserved store, fallback policy or window design.

## Done when

- [ ] Compare the saved file, journal mode and rows after a refused open in DELETE and WAL mode. Include a supported database and a separate failure.
- [ ] Give the minimal Files caller change, a small replay and outstanding checks. Show how a caller distinguishes an unsupported version without parsing a message.
