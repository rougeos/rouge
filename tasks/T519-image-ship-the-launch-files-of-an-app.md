---
id: T519
title: Image: ship the launch files of an app that runs without a window, the system apps' list, and their test (D225)
status: queued
owner: os-coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T14:22Z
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
