---
id: T1414
title: Files — Keep Save from selecting a different folder after New Folder
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:13Z
parent: T659
---

## Goal

In T1412, Save made Album in Project. A second window moved Project and another Project with its own Album took its place before the reply arrived. Save selected the unrelated Album by name.

Use the browser’s existing way to confirm the created folder when possible. If the destination is uncertain, leave the draft and the selection alone. A successful creation must never be repeated.

## Done when

- [ ] Make the original case fail before the change. Cover a moved or replaced parent, a replaced child and an unconfirmed result. Check unchanged creation, name conflicts and leaving the dialog. No automatic submission, retry or deletion.
- [ ] Review the nonvisual controller fix, check both Linux results and compare with main. Keep the native chooser and installed route with T659.
