---
id: T2388
title: Tasks: avoid Vite timeouts when opening a website preview
status: in-progress
owner: branding-coordinator
area: branding
created: 2026-12-28
updated: 2026-12-28T13:38Z
parent: T1645
---

## Goal

Make previews start reliably, especially the home page on the owner’s machine under load. Keep the task thread, live edits and cleanup on close.

Owner, 2026-12-28

"I'm getting a vite server timeout when trying to open the homepage from the tasks app."

## Done when

- [ ] Measure startup through the Tasks launcher and identify what makes it slow.
- [ ] A slow start can open without losing the task, and closing or failing stops the server.
- [ ] Check the real homepage off screen, verify the web build and land the fix.

## Log

- 2026-12-28T13:38Z The owner’s latest launch took 39 seconds of the 45 allowed by Electron. It now returns HTTP 200 in 113 ms and shows the expected page. Leaving that session untouched and measuring an isolated copy.
- 2026-12-28T13:38Z Owner, 2026-12-28
  - "It ended up working. Maybe we need a longer timeout."
