---
id: T519
title: Image: ship the launch files of an app that runs without a window, the system apps' list, and their test (D225)
status: queued
owner: os-coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T18:21Z
---

## Goal

Asked by the desktop, from the design the owner accepted on 2026-12-22 (D225, task T486).

What the image needs (kit/docs/proposals/app-lifetime.md, section 8, "The base system"):

- for each app of ours that declares it runs without a window (Files first): its desktop entry with DBusActivatable=true, its D-Bus service file and its user unit, generated at build time from the app's declaration. The framework's command writes them (kit-react service-files, step 2 of the build, not written yet); the element installs them;
- the image's list of our own system apps that may run with no window and no indicator: Files alone today (D225, point 2), read by the session's background service;
- a check in the image's tests: an activated app runs in its unit in app.slice; a second activation reaches the same process; a Flatpak app's Activate works the same way; a sandboxed caller is refused by one of ours.

It waits for the framework's launch step; the desktop's coordinator says when the command exists.

## Done when

- [ ] The three files installed for Files from its declaration
- [ ] The list of system apps in the image, with Files alone
- [ ] The image test passes on both architectures

## Log

- 2026-12-22T14:45Z Coordinator: from the desktop coordinator (its measurement in T486's first step), for the unit of an app that runs without a window: Environment=MALLOC_ARENA_MAX=2. Without it the launcher starts itself once more to set it (about 14 ms of each cold start); with it a kept process holds about 33 MB of private memory, not 88. Since the framework's command writes the unit, this is a line of the generated unit; the image only installs it. A wider form (the same setting for every app of ours) is the desktop's T522, to come with measurements
- 2026-12-22T18:21Z Coordinator: the framework's launch step is on main (8f26d575: the launch interface and the command that writes the three files, as the apps coordinator verified). Still to come before this can be built: Files' own declaration and activation (apps T552, in work), the fix that lets the image's resolver read the apps folder (apps T559, with the desktop's check T257), and a desktop pin that holds all three. Then the image agent prepares the element's change and I read it
