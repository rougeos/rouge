---
id: T504
title: Video player — Open and play a local video
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-26T18:03Z
parent: T118
---

## Goal

Start with a local file. Identify the required decoding, audio and video surface interfaces with Kit and OS. Confirm the intended design reference.

## Done when

- [ ] Play, pause and seek a local file. Verify synchronized sound and picture and explain unsupported formats.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:30Z D408 governs media controls. Declare the player’s own MPRIS name or family in the package. When testing playback, check Now Playing, media keys and the identity Kit shows for the running app. OS has announced the decision and is implementing it.
- 2026-12-24T07:12Z The OS change in 68e01172b describes cover art under The picture of the song that plays in os/docs/apps.md. For an unsandboxed player provide it inline. T1277 still covers the sandboxed app data, cache and temporary folders. No existing app refers to the old socket.
- 2026-12-26T14:31Z The owner proposed browsing a Plex or Jellyfin library on 26 December 2026. T1685 follows local playback and keeps the player usable without connecting an account.
- 2026-12-26T18:03Z started
