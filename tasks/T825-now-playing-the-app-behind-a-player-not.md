---
id: T825
title: Now playing: the app behind a player, not the name it claims
status: in-progress
owner: t194-overlays, after T719
area: kit
created: 2026-12-23
updated: 2026-12-23T13:48Z
---

## Goal

The bar says which app is playing, and an app cannot pass for another.

The base's rule (D408): whoever shows a player shows the app behind it, found from the process that owns the player's name on the bus, never the name the player gives itself. Today player.current passes on the player's own name. No screen on main uses it; the now playing pill (T555) does in two places.

## Done when

- [ ] player.current gives the app behind the player, as an app id and its installed name (T613), for a sandboxed app and for an app the system started in a unit of its own
- [ ] A player that is neither, such as a program started in a terminal, has no app name, and the pill shows the track without one
- [ ] The player's own name is not given to authors as an app's name; the package's README and changes.md say what changed
- [ ] A test with a player that claims another app's name

## Log

- 2026-12-23T13:48Z started
