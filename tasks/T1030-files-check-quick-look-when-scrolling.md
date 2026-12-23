---
id: T1030
title: Files — Check Quick Look when scrolling through a large folder of pictures
status: queued
owner: Files pictures agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:40Z
parent: T650
---

## Goal

In T988 the test released published thumbnails at teardown. Files leaves them with their readers so Quick Look can hold a picture after its row leaves the screen. Check how much space they use during a long session without a harness holding old pictures.

Use the real Files listing and Kit pixel registry with generated data. Cover switching between a list and the larger grid size, keeping the selected image available after scrolling, and releasing the last view.

## Done when

- [ ] Measure live and peak usage, refused foreground and background pictures and recovery in repeated passes. Separate normal collection from any forced diagnostic pass. Report the input sizes, number of visible entries and limitations.
- [ ] Check whether the selected thumbnail remains valid after its row leaves the screen and whether old and newly selected images can be mixed. Report any needed change on the owning task. No persistent cache or design change.
