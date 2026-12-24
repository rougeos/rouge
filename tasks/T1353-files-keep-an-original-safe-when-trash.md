---
id: T1353
title: Files — Keep an original safe when Trash and a transfer overlap
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:12Z
parent: T1339
---

## Goal

A person can choose Copy To or Move To in one browser and send the same Home item to Trash in another. The two actions now share a cache, but were checked separately. Try that overlap before the actions are wired into the browser.

Use temporary generated files only. Keep the decision about moving across disks in T1297 and the interrupted folder choice in T1170.

## Done when

- [ ] Exercise both browser controllers together on the reviewed tree. Hold the destination choice, queue admission and an in-progress operation in turn. Try restoring, replacing a name and closing a browser. Check the contents and identities of both items and any Undo.
- [ ] Record where each command becomes independent of the browser, the actual calls, transfer results and final contents. Isolate any lost data or false success with a minimal replay. Leave user policy and visual changes out of the trial.

## Log

- 2026-12-24T09:12Z started
