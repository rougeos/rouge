---
id: T2489
title: Several people: the music of the person who goes behind is paused
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-28T22:39Z
---

## Goal

When somebody else comes to the front, the sound of the person who goes behind stops: "music pauses, other sounds are silent" (D265).

The base takes the speakers from them. A player does not notice and goes on into silence, so its place in the song is lost (T1940).

The desktop pauses the players itself, by the way the menu bar has for its own Pause button. Nothing goes on by itself when the person is back: they press Play.

It is needed before a second sign-in is offered to people.

## Done when

- [ ] Going behind pauses each player that plays, once, on a stand-in for two players; one that was paused already stays as it was
- [ ] Coming back to the front starts nothing
- [ ] A player that does not answer holds nothing up
- [ ] Tried on an image with two people

## Log

- 2026-12-28T22:29Z started
- 2026-12-28T22:33Z Written on kit/t2489-music-behind (f6b4cda411): the feed says `behind` to the desktop's program, which asks the system helper for one pause of every player that plays.
  - Each is asked once and side by side, so one that does not answer holds up no other; one that is paused already, or cannot pause, is told nothing.
  - Going on a hosted runner now: the helper's check, the feed's, the compositor's and the whole program's under our compositor (gh-52399985282).
- 2026-12-28T22:33Z The first job was stopped before it judged anything: no run has built these sources, and its command did not build the native module. The same checks run in gh-52400036481, which does.
- 2026-12-28T22:39Z gh-52400036481 ended early: 166 unit tests of the helper passed, then its script stopped at a folder that was not there, and judged nothing more. The same checks go again on 850de7c302 in gh-52400967683.
