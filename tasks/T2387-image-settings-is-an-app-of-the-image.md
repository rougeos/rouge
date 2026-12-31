---
id: T2387
title: Image: Settings is an app of the image, started from the dock
status: done
owner: t-settings-image
area: os
created: 2026-12-28
updated: 2026-12-28T20:58Z
---

## Goal

The owner wants the desktop on the test PC clearly more complete by the morning of 2026-12-29. Working pieces ship before their design rounds are done (the owner, 2026-12-28: "I can provide feedback on the tasks later, shouldn't prevent from shipping something.").

Apps builds Settings' first working view (T498): the design of T372 with this computer's real power and sound readings, and no invented values.

This task is the base system's half: the element, the unit and the entry, its place in the image, and the test. It follows os/docs/apps.md, with Files as the model.

Unlike Files, Settings does not run without a window and does not start at sign-in.

## Done when

- [x] Settings (com.rougeos.Settings) is built from apps/settings into the test and development images, as Files is
- [x] It opens from the launcher and by its name on the session's bus, in its own unit, and ends with its last window
- [x] Test G7 opens it on an image and reads the picture: real readings or none, no invented ones
- [x] It is on the test PC

## Log

- 2026-12-28T13:45Z started
- 2026-12-28T13:45Z Base system's half is written on base/settings-image (not pushed): element, list lines, G7 step, os/docs/apps.md. Source checks pass. No build yet: the element needs Settings' first window from Apps (T498).
- 2026-12-28T13:50Z The image side is written and read by the coordinator: the element, its place in the test image and a step of G7 that opens Settings from the launcher and by its name. Nothing is built yet: it waits for the app itself on main (T498). Apps has the exact list of what the element needs.
- 2026-12-28T13:58Z Element's steps run outside BuildStream against Settings' first window (1696c366f): declaration, offline build, session files, their checks and the install all pass. Ready for the nineteenth image with the pin; not built as an element yet.
- 2026-12-28T15:38Z In the nineteenth joint branch, whose image for arm64 is built with Settings as an element; the one for x86_64 is still building. Test G7 opens it there. Nothing else is to do before that run's result.
- 2026-12-28T17:18Z In both whole runs of tonight, and its repaired test runs by hand (52342551380). The looks at the launcher, the dock and Settings on the test PC follow the landing.
- 2026-12-28T17:20Z The repaired test is green on an image: 61 of 61 rows (52342551380). The Japanese field is brought into the window by hiding two fields above it, and the clicks stay real. It runs once more on the twentieth's own image.
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:13Z checked: Settings (com.rougeos.Settings) is built from apps/settings into the test and development images, as Files is
- 2026-12-28T19:13Z checked: It opens from the launcher and by its name on the session's bus, in its own unit, and ends with its last window
- 2026-12-28T19:13Z checked: Test G7 opens it on an image and reads the picture: real readings or none, no invented ones
- 2026-12-28T19:13Z Settings is an app of the test and development images, on main (c679471ad, run 52346729081). G7 opens it from the launcher and by its name, and reads its picture. Left: the test PC.
- 2026-12-28T19:14Z G7 opens Settings under the dock on main (c679471ad, run 52346729081), from the launcher with the keyboard and by its name without it.
- 2026-12-28T20:58Z On the test PC (image 1.20261228.8253): Settings opens from the launcher, the dock and the system menu, always as one window, with its Power and Sound pages.
- 2026-12-28T20:58Z checked: It is on the test PC
- 2026-12-28T20:58Z done

## Result

On main and on the test PC: Settings is an app of the image, started from the dock, the launcher and the system menu.
