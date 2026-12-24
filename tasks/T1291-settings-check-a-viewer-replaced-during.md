---
id: T1291
title: Settings — Check a viewer replaced during a default app choice
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:49Z
parent: T645
---

## Goal

In Files T1288 a viewer with the same ID but another name replaced the app shown in Open With. Settings can save an app from the default list or from a direct invitation. Compare those paths with Kit T1290 before the new press contract is chosen.

Review existing code on main with generated readers and a recording writer. Keep the real preferences, public interfaces and previews untouched.

## Done when

- [ ] Check a default opened manually and by invitation. Compare a changed name for the same ID, a removed viewer, a different file type and a refresh that overlaps a save. Separate stale callbacks from a still current callback with an old list. Check if the screen can claim the earlier name after readback.
- [ ] Report what Settings can guard with current Kit, what must be checked when saving and what to exercise when Kit T1290 is available. Preserve the existing handling of ambiguous writes. No real default changes.
