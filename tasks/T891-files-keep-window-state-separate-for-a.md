---
id: T891
title: Files — Keep window state separate for a trial installation
status: queued
owner: Files data agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:35Z
parent: T117
---

## Goal

Files currently constructs the database path with the shipped app ID. Kit T883 can package the app under a different ID. Keep each installation’s window state in its own data folder using the same contract as Kit T757.

Preserve generated fixture isolation. Verify what the image, packaging and development launchers set before changing the path. Keep the Home browsing root independent of state storage.

## Done when

- [ ] Use the application data folder identified by Kit. Reopen the existing installed window database without losing state. A trial ID and the shipped app must never write each other’s database.
- [ ] Check generated production and trial launches, missing or inappropriate data folders and the existing headless fixtures. Verify with Kit packaging and both Linux targets before landing.
