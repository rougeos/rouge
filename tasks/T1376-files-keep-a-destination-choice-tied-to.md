---
id: T1376
title: Files — Keep a destination choice tied to its original selection while browsing
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:53Z
parent: T1343
---

## Goal

Check the existing Copy To and Move To controllers while choosing a folder. Does a resize, a change to a different row or a file arriving in a busy source folder silently dismiss the chooser? Compare those events with actual selection changes and a replacement under the selected name.

Identify which notifications reach a real mounted browser and what can be kept without giving up the checks on sources, parent folders and the destination.

## Done when

- [ ] Run the browser controller, chooser and queue on generated folders with a pending choice. Compare the harmless and material changes before confirmation and while preparing. Record any visible interruption, admissions and filesystem changes.
- [ ] Provide a repeatable example, proposed scope if warranted and the behavior that must stay unchanged. Keep design and production code unchanged.

## Log

- 2026-12-24T09:53Z started
