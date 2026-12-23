---
id: T925
title: Files — Keep an explicit Open request alive while browsing
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:01Z
parent: T644
---

## Goal

A person opens a selection of photos, then immediately browses another folder. If the viewer is still starting, Files can cancel delivery and leave an empty viewer. The same cleanup runs for one file.

Separate the lifetime of an explicit Open command from the selection that showed it. Retiring the old view must never select a new target, bring back an old chooser or submit another request. Keep Kit responsible for delivery and file access.

Exercise the T713 and T921 controllers without launching a real viewer or changing the design.

## Done when

- [ ] Reproduce a lost handoff with a slow controlled recipient. Cover one file, Open With and a group. Change selection, navigate, replace a row and rebuild a folder snapshot while the recipient starts.
- [ ] Let the submitted request finish exactly once for the original arguments. Retire stale replies and chooser actions. Explicit Cancel must still distinguish delivery, uncertainty and files never sent.
- [ ] Review and check with Kit T850 on both Linux targets before landing. Keep native UI verification with T644.
