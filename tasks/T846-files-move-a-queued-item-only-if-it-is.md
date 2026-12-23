---
id: T846
title: Files — Move a queued item only if it is still the one selected
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:58Z
parent: T814
---

## Goal

Connect the Files transfer queue to Kit T834 for moves within one volume. Use the saved item and parent identities on every attempt. Keep the existing destination if a name is taken. Never turn a refused move into copy and delete.

A rename transfers no bytes. Refresh both affected folders and their cached descendants after a successful move. Keep the lifetime decision in T799 separate.

## Done when

- [ ] Check conflict, Keep Both, cancellation, parents changing, a replaced source, raw names and crossing volumes. A completed move stays completed after a late Cancel. Do not silently undo a rename after a concurrent change.
- [ ] Review Kit’s remaining window between checking and renaming. Exercise the real operation on both Linux targets in generated folders before landing.
