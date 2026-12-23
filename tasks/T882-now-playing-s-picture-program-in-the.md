---
id: T882
title: Now playing's picture program in the image: its socket, its unit and the checks
status: in-progress
owner: now-playing agent
area: os
created: 2026-12-23
updated: 2026-12-23T16:15Z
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

## Log

- 2026-12-23T16:13Z OS coordinator: started now, on a branch from the desktop's next pin, so that it is ready when that pin is on main.
  - The program itself is Kit's and on main (T677). Its first step gives pictures inside the player's message and from a sandboxed player's own folders; pictures from the web come later.
  - Both outside readings are mine to run, before it merges.
- 2026-12-23T16:13Z assigned: now-playing agent
- 2026-12-23T16:13Z started
- 2026-12-23T16:15Z The picture program comes from the same Cargo workspace as kit-system, and compiles the same 58 crates (cargo tree, both programs). So one build gives both.
  - Found on the way: since the desktop's next pin, kit-system has a second package of ours in it, and the element's licence step still expects one. Reported to the coordinator, as the pin's run is on.
  - The framework's helper connects to a socket directly in the person's runtime folder, and the services' page wants a folder for each service: the two disagree, and the unit has to serve both.
