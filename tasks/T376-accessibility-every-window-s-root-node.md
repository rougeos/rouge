---
id: T376
title: Accessibility: every window's root node is named Demo
status: queued
owner: kit coordinator (queued, not started)
area: kit
created: 2026-12-22
updated: 2026-12-22T00:49Z
---

## Goal

A window's root accessible node is named "Demo" in every app, most likely a default of the renderer's backend, not the app's name.

Found by the localization agent on 2026-12-22 while writing the check that every text is a message (T170): the check has to skip that node.

A screen reader would announce every window of ours as "Demo".

## Done when

- [ ] The root accessible node of a window carries the window's title (the app's name), on Linux and on macOS
- [ ] A conformance check reads it in two apps
- [ ] T170's pseudo-language check no longer skips the node

## Log

- 2026-12-22T00:49Z assigned: kit coordinator (queued, not started)
