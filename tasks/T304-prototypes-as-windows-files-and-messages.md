---
id: T304
title: Prototypes as windows: Files and Messages startable on their own, for the first image
status: in-progress
owner: prototype windows agent
area: kit
created: 2026-12-21
updated: 2026-12-21T05:36Z
---

## Goal

For the first image the owner plays with (T299): the Files and Messages prototypes exist only as canvas entries, and the canvas runs only in dev mode, which is not on the image.

Each becomes startable as a window of its own, over the fake data it already uses, so that the dev image can open real windows that look like our apps: moved, resized, maximized and closed under our compositor.

They stay prototypes: nothing is added to what they do, their canvas entries stay as they are and render the same component, and they are not the apps the apps' coordinator will write.

## Done when

- [ ] kit-react build and start open the Files prototype and the Messages prototype each as a window of its own, on Linux under our compositor and on macOS; the canvas entries unchanged (pictures identical)
- [ ] A behaviour check opens each and reads its tree; resizing the window re-lays out without a fault
- [ ] What the image needs to install them stated for the image agent (T299); landed on main on a run the coordinator has read

## Log

- 2026-12-21T05:36Z started
