---
id: T2454
title: Image: the program that reads the apps' menus stands beside the desktop's helper
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T05:19Z
parent: T741
---

## Goal

The desktop's one program that reads the apps' menus, `rouge-menus` (`kit/system/menus`), comes to `main` with the 66th build of the desktop. Nothing in the image builds or installs it yet.

The launcher asks it for the front app's commands from the 67th build on. Without the program in the image, the launcher finds none and says nothing of it.

What it needs:

- `kit/system.bst` builds the package `rouge-menus` too and installs it beside `kit-system`.
- No unit, no socket and no bus activation: the desktop's program starts it as its child, once a session.
- No new crate from elsewhere: only two packages of our own are added to the lock file of `kit/system`.
- It takes the name `com.rougeos.Menus` on the person's own bus. No policy file is needed.
- Nothing is granted to apps in a sandbox. Whether they may show their menus is the owner's to say.

## Done when

- [ ] The image has the program `rouge-menus` beside `kit-system`, owned by root, 0755
- [ ] The license step's list of our own packages names it, and the comment about bus names is true of each program

## Log

- 2026-12-28T19:42Z assigned: os-coordinator
- 2026-12-28T19:42Z Taken: it goes into the image with the change that moves the desktop's pin to the sixty-sixth version (the twenty-third joint branch).
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589. The points still open above stay open.
