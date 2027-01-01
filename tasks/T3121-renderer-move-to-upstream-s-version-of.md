---
id: T3121
title: Renderer: move to upstream's version of January
status: in-progress
owner: t3025-port
area: kit
created: 2027-01-01
updated: 2027-01-01T22:25Z
parent: T385
---

## Goal

The owner, 2027-01-01, on T3025: “Are they actively working on lists? If not, begin today, and maybe find solutions for lists after you re-apply our patches.”

They are not (the log of T3025 says what was looked at). So the move begins today.

Our changes, about 200, are carried over to upstream's version of 2 January one after the other. In a trial 108 fit untouched, 68 needed small work and 14 had to be written anew. Nine of those 14 are one family: how scrolling feels, for which upstream now has a way of its own.

After that comes the speed of long lists. Switching from one to another was 15 to 35% slower in the plain new version, 0.2 to 0.8 thousandths of a second.

The desktop stays on today's version until all of it is green and measured (D215).

## Done when

- [ ] All our changes stand on upstream's version, or the record says why one was dropped or written anew
- [ ] It compiles, and our own suites are green on both processors
- [ ] Switching between long lists is measured in our own apps, old against new; where it is slower, what can be done is tried
- [ ] Size, memory of a build, start, the cost of a key and the pictures are measured, old against new, and the macOS checks of the steps are done
- [ ] The owner knows the figures for lists before the pin moves, if they are still slower

## Log

- 2027-01-01T21:46Z started
- 2027-01-01T21:46Z Begun: our changes are carried over to upstream's version 9f9132181e (2027-01-01T21:03Z), 43 commits past the one of the trial. Nothing is pushed and the pin does not move yet.
- 2027-01-01T22:01Z 72 of 203 changes are carried over, set aside or found needless; nothing compiled or pushed yet.
  - Upstream now has its own CPU painter for popups and its own dating of input, so ours go or shrink.
  - The scroll changes are done together at the end, on upstream's new interface.
- 2027-01-01T22:25Z Renderer carry-over: all 204 patches handled (89 clean, 69 adapted, 6 rewritten, 24 dropped or needless, 13 of the scroll family and 2 others still to write). First whole compile of the chain is running.
