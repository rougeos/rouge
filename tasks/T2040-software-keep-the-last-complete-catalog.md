---
id: T2040
title: Software — Keep the last complete catalog through a failed commit and restart
status: queued
owner: apps-catalog-restart
area: apps
created: 2026-12-27
updated: 2026-12-27T11:57Z
parent: T892
---

## Goal

The private T2030 replacement trial relied on a successful outer metadata commit and a trusted request order. Check what Software can safely publish after a failure or restart with two readers and delayed results from an older job.

Use generated data and the current search reader. Keep an unrelated source available and respect its origin. Keep this independent of the catalog reader choice in T1003.

## Done when

- [ ] Interrupt the replacement transaction before and after commit in isolated processes. Check what the database and both readers can see, including a superseded request and a previous session.
- [ ] Compare the smallest safe way to recover and order work with the existing T2030 method. Report the replay, retained data and constraints for the importer. Leave installation and the service alone.
