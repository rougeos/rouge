---
id: T351
title: Session start: the first windows are placed before the strip has its zone, and sit behind it
status: in-progress
owner: t253-shell-pieces
area: kit
created: 2026-12-21
updated: 2026-12-21T14:04Z
---

## Goal

Seen by the coordinator on the first play image, started in a VM (1280 by 800) the way the owner will start it: the two windows the session opens at its start (Tasks and Demo) are placed against the whole screen, not the area above the strip, so their bottoms sit behind the strip (Demo by 26 points, Tasks by 24).

The cause, read from the window list: Demo is centered in 1280 by 800 exactly, and Tasks is one cascade step from there. The session's unit is reported ready as soon as the compositor listens, the play set's unit starts at once, and the windows' first frames came before the strip had given its zone. A window opened later (Files, from the strip) is placed above the strip, as designed.

The coordinator's design: the compositor reports the session ready only when every shell process it was given has committed its first surface (so their zones count), or after a short bound, whichever comes first; a shell process that fails does not hold the session past the bound.

## Done when

- [ ] A check, written first and seen to fail: with a shell process that gives its zone late, the session is reported ready only after it; with one that never comes, at the bound
- [ ] On the image: at session start the play set's windows lie wholly above the strip (a line in the image's graphics check)
- [ ] The compositor's README says when the session is ready; nothing else changes for a window opened later

## Log

- 2026-12-21T14:04Z started
