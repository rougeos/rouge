---
id: T1365
title: Files — Follow a removal refused while the Store is updating the app
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:32Z
parent: T1314
---

## Goal

T1314 needed a fresh read after a competing change completed. Check what a person can do in Files when the Store still owns the job and the first subsequent inventory is already out of date.

Use the current controllers and isolated generated replies. Keep the removal choice bound to the exact installation. Never call a real service or remove anything.

## Done when

- [ ] Exercise a delayed competing job, changes in a second branch, cancellation, loss of the connection and closing one browser. Check the open question and a new attempt against the service calls and current installation.
- [ ] Record the smallest reproducible consequence if a stale action survives, or show why the current checks suffice. Separate what the service guarantees from what the app displays.

## Log

- 2026-12-24T09:32Z started
