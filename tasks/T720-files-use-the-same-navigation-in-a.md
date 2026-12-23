---
id: T720
title: Files — Use the same navigation in a browser and two file dialogs
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:24Z
parent: T659
---

## Goal

Share the existing Back, Forward, enclosing folder and search behavior through an app controller. Keep each visit history local to its browser or dialog. Use the current browser state and the T707 request model.

Do not change the visible design or add persistence. Desktop visits must continue to respect newer local choices. A Save name belongs to the request even while moving through folders.

## Done when

- [ ] Exercise two dialogs and one ordinary browser concurrently. Verify Back, Forward, a new visit, enclosing folders and search with exact names and independent selection.
- [ ] Cancel one request during a visit. Keep the other request and the saved browser row intact. Check the browser’s desktop visit path and retain existing behavior.
- [ ] Review the common controller with the main browser and the two generated requests. Land after the relevant hosted checks. Keep T659’s visible interaction separate.

## Log

- 2026-12-23T10:24Z started: Extracting existing browser navigation into a controller for one ordinary window and two independent T707 requests. Checking desktop handoff and newer choices with generated folders.
- 2026-12-23T10:24Z The desktop already guards each prepared folder by its current stored window snapshot. The new hook will also scope the supplied callback to one committed view. A dialog uses only its own current snapshot and request update method.
