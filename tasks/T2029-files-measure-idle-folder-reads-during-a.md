---
id: T2029
title: Files — Measure idle folder reads during a burst of edits
status: queued
owner: apps-idle-folders
area: apps
created: 2026-12-27
updated: 2026-12-27T11:28Z
parent: T1882
---

## Goal

The session keeps up to 16 folder listings warm after closing the browser. T1882 counted the watches after visits. Check the cost of changes while the browser is closed and when another folder is still visible.

Use generated rows and controlled notifications under build. Keep the current behavior for a user opening Home after an edit. Leave the installed app and design branches alone.

## Done when

- [ ] Measure listings read and work retained during repeated changes to one or several idle folders. Include a quiet baseline and one folder with a visible reader. Compare time to the latest rows after reopening.
- [ ] Check deletion and replacement while idle, including two rapid changes during a held read. Record whether visible work has to wait, what drains on close, a replay command and the limits. If read amplification is material, compare a narrow private change without changing the app.
