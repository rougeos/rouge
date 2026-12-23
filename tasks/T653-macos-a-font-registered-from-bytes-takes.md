---
id: T653
title: macOS: a font registered from bytes takes twice its size in memory
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T06:37Z
---

## Goal

Measured in the emoji round (T131), 2026-12-23: a font registered from bytes on macOS takes about 2.2 times its file's size in memory.

It matters for an app of ours that ships a font of its own on macOS. On our desktop the fonts are the system's and are mapped from the image.

## Done when

- [ ] The second copy is named, with a measurement A font registered from bytes on macOS costs about its own size once, or the reason it cannot is written down
