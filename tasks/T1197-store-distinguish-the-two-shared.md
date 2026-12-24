---
id: T1197
title: Store — Distinguish the two shared appearance files from app requests
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:10Z
parent: T508
---

## Goal

OS T1188 gives every sandboxed app read access to two GTK style files. The App Store and Settings need to distinguish this default from rights the app requested. Keep the complete report available and retain the distinction between a missing answer and a confirmed empty answer.

Check the new OS records with the proposed reader and the current Store. Include T931, which counts all grants. Leave the registered previews, the Kit reader and system permissions unchanged.

## Done when

- [ ] Compare both offered and installed reports, with and without the new rows. Show how to identify just these two unconditional image grants by exact name and read level. Preserve explicit requests, other origins, conditions, broader folders, partial access and refusals.
- [ ] Rehearse the T931 check with the proposed service records and confirm the permitted calls, raw counts and error handling. Report any change needed in the Store or Settings and the limits of this trial.
