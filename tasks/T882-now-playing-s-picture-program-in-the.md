---
id: T882
title: Now playing's picture program in the image: its socket, its unit and the checks
status: queued
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T15:16Z
---

## Goal

The menu bar shows the real picture of the song that plays (T677, on main). In the image it needs its program, a socket and a unit, which the desktop's pin does not bring by itself.

The program finds the picture that a player names, and one confined part of it may fetch it from the web. So it is a service that a local program can reach, and one that talks to the network.

Until this lands, the bar on the image shows the color gradient, as decided for a song without a picture.

## Done when

- [ ] The program, its socket and its unit are in the TEST and dev images, held against service-check
- [ ] Both outside readings of what the image runs, the units included
- [ ] On the image: a sandboxed player's picture is shown; a player that is not known gives only a picture inside its message; no web access to this machine's own network
- [ ] Seen on the lab PC with two real players
