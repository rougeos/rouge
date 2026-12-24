---
id: T1232
title: Files — Bring back the named browsers together without mixing their state
status: queued
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:50Z
parent: T1113
---

## Goal

T426 proposes restoring several named browsers in one render. T1229 checked one at a time. Exercise the existing window rows together in scratch before the framework changes.

Check two saved folders, an unrelated older row and an unknown key. Repeat with one window already running. Use generated folders, a recording host and real Files components. Leave the native API and production launcher alone.

## Done when

- [ ] Confirm that the same render can name two distinct browser roots and show the corresponding folders. Ignore unknown or repeated names, keep unrequested rows intact and cover an empty match.
- [ ] Exercise selection, a resize, closing one window, a late callback, and a second request while the other remains open. Report what works with existing Kit and what still needs T426.
