---
id: T1685
title: Video player — Browse a Plex or Jellyfin library
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T14:30Z
parent: T504
---

## Goal

Owner, 26 December 2026

“Ideas for apps: let the video app connect to a plex/jellyfin server to view a library.”

Explore browsing an existing Plex or Jellyfin library from the video player. Let a person connect to a server, choose a library and inspect a movie or an episode. Keep local playback available without a server.

Start with browsing. Decide separately how a selected title should play and whether playback progress should sync.

## Done when

- [ ] Show how someone connects, chooses a library and browses movies, shows, seasons and episodes. Review the design with the owner using sample libraries.
- [ ] Check both Plex and Jellyfin with test libraries. Show only libraries the signed-in account can access. Distinguish an empty library, an unavailable server and a sign-in that has expired.
- [ ] Disconnect and confirm that another account cannot see the previous account’s library. Check that local files still work offline.
