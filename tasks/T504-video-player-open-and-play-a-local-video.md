---
id: T504
title: Video player — Open and play a local video
status: queued
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-23T11:30Z
parent: T118
---

## Goal

Start with a local file. Identify the required decoding, audio and video surface interfaces with Kit and OS. Confirm the intended design reference.

## Done when

- [ ] Play, pause and seek a local file. Verify synchronized sound and picture and explain unsupported formats.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:30Z D408 governs media controls. Declare the player’s own MPRIS name or family in the package. When testing playback, check Now Playing, media keys and the identity Kit shows for the running app. OS has announced the decision and is implementing it.
