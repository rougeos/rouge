---
id: T853
title: Task Manager in the image
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-24T08:26Z
---

## Goal

Task Manager ships with the desktop, in the image, like Files and Settings.

The owner, 2026-12-23, answering T787 with the first option: "Ship with the desktop and read this account's app usage directly."

It reads the processor and memory use of this account's running apps from the kernel's groups, with Kit's source (T788). It needs no service and no right of its own. What is read beyond the account's apps, and ending an app, stay open (Q503).

## Done when

- [ ] Task Manager is among the image's apps, with its entry and its icon, in the desktop's pin that first has it
- [ ] In the image, it shows a running installed app and an app of the image with figures that agree with the service manager's
- [ ] It cannot read another signed-in account's apps, shown by a test

## Log

- 2026-12-24T08:26Z Waits for Apps: the window is still in its design round (T506); on main there is only the part that reads the figures. Apps says when the program, its entry and its icon are on main; then it goes into the next pin.
