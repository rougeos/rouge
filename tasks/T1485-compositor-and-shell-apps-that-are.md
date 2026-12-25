---
id: T1485
title: Compositor and shell: apps that are paused when memory runs out, and the person's choice
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T10:25Z
parent: T1308
---

## Goal

When memory runs out, the system pauses the apps and the desktop asks the person what to quit (D173, D197).

The base system's half is a service that pauses, says what is paused and takes two orders: end this one, go on. This task is the desktop's half: the dialog, and a compositor that does not lose a paused app.

Today an app that does not read is disconnected once a small buffer is full, and it exits when it goes on. In the trial that took between 400 and 1500 movements of the pointer over its window.

## Done when

- [ ] At once, and useful without the rest: the buffer for each app is larger, so that an app which hangs for a moment is not lost
- [ ] While apps are paused the compositor sends them nothing, waits for none of them, keeps their last picture, and does not call them hung
- [ ] The dialog takes pointer and keyboard in the frame in which the pause is told; it lists apps and environments by name with their memory, another person's as one line, with End and Go On, and never answers for the person
- [ ] After going on every app gets the present state (size, focus, screens) and is still there

## Log

- 2026-12-25T10:25Z From the OS side, tried three times on the test PC with Chromium: an app is ended by stopping its unit or scope through the person's service manager, not with `flatpak kill`. After `flatpak kill` a helper process and its scope stay (about 25 MB, no window, not listed by `flatpak ps`), which would look like an app that still runs. An app can have more than one scope.
