---
id: T968
title: Files — Start an installed app from the shared desktop list
status: queued
owner: Files apps agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:32Z
parent: T771
---

## Goal

Provide the nonvisual controller for the installed rows in the Apps location. Use the shared Apps list and Kit’s startApp. Dispatch an explicit action in its original call so the desktop can use the press. No scanning folders or waiting on a second registry.

Keep T771’s design, icons on the screen, real launches, retained data, removals and data access separate. Do not infer an uninstall from an absent row.

## Done when

- [ ] Use one visible row per listed canonical ID. Distinguish missing, empty, changing and unavailable lists. Cover aliases, identical labels, rename, disappearance, late responses and a built-in app.
- [ ] Exercise activation, start, refusal, missing app, cancellation, failure and unknown delivery with a controlled host. An uncertain launch must never repeat by itself. A stale action must never start another item.
- [ ] Review controller and tests on both Linux targets and check the landing. Keep the installed check in T771.
