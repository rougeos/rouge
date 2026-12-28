---
id: T2357
title: Dev environments: linking an app, the two offers, the dialog and the apps menu
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T10:04Z
parent: T826
---

## Goal

A person links an app to an environment when they install it, when it first tries to run a command, or in Settings (D432).

The owner's words for the dialog are in D457: "Editor can read and change everything in work, including what you type in its terminals."

It waits for the base's links, and for the look of the permission dialog (T1734). The offer in Software and the page in Settings are Apps'.

## Done when

- [ ] The dialog never takes the keyboard by itself and is never behind the lock
- [ ] An app's icon opens the environment linked first, and its menu offers the others
- [ ] The menu bar shows the environment's name
- [ ] A no is remembered; closing the dialog is not a no
