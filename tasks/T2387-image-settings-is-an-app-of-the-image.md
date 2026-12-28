---
id: T2387
title: Image: Settings is an app of the image, started from the dock
status: in-progress
owner: t-settings-image
area: os
created: 2026-12-28
updated: 2026-12-28T13:58Z
---

## Goal

The owner wants the desktop on the test PC clearly more complete by the morning of 2026-12-29. Working pieces ship before their design rounds are done (the owner, 2026-12-28: "I can provide feedback on the tasks later, shouldn't prevent from shipping something.").

Apps builds Settings' first working view (T498): the design of T372 with this computer's real power and sound readings, and no invented values.

This task is the base system's half: the element, the unit and the entry, its place in the image, and the test. It follows os/docs/apps.md, with Files as the model.

Unlike Files, Settings does not run without a window and does not start at sign-in.

## Done when

- [ ] Settings (com.rougeos.Settings) is built from apps/settings into the test and development images, as Files is
- [ ] It opens from the launcher and by its name on the session's bus, in its own unit, and ends with its last window
- [ ] Test G7 opens it on an image and reads the picture: real readings or none, no invented ones
- [ ] It is on the test PC

## Log

- 2026-12-28T13:45Z started
- 2026-12-28T13:45Z Base system's half is written on base/settings-image (not pushed): element, list lines, G7 step, os/docs/apps.md. Source checks pass. No build yet: the element needs Settings' first window from Apps (T498).
- 2026-12-28T13:50Z The image side is written and read by the coordinator: the element, its place in the test image and a step of G7 that opens Settings from the launcher and by its name. Nothing is built yet: it waits for the app itself on main (T498). Apps has the exact list of what the element needs.
- 2026-12-28T13:58Z Element's steps run outside BuildStream against Settings' first window (1696c366f): declaration, offline build, session files, their checks and the install all pass. Ready for the nineteenth image with the pin; not built as an element yet.
