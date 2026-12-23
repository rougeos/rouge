---
id: T936
title: Files — Confirm several documents or a folder in a chooser
status: queued
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:19Z
parent: T659
---

## Goal

An app can ask to open several documents or a folder. The current Files request can confirm only one regular file. Reuse its live folder and cancellation checks before the desktop grants access.

Start with an isolated trial. A confirmed row is still a selection inside Files. No caller receives a Home path or access from this code. Kit T935 covers the transport and OS T341 the image. Keep the T929 replacement decision separate.

## Done when

- [ ] Agree the supported shapes and cancellation rules with Kit T935. Keep the simple one-file Open and Save cases working.
- [ ] Use a generated Home and two requests. Confirm an ordered set of exact byte names or one folder. Refuse the entire choice if the selection or listing changes during confirmation. Check caller loss, cancellation and an independent Save draft.
- [ ] Review the actual Files logic and both Linux results before landing. Report separately what needs the portal, parent window, grants and design approval.
