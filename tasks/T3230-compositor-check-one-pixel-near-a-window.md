---
id: T3230
title: Compositor check: one pixel near a window's edge was black before its grips were shown
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:20Z
---

## Goal

Seen once, on 2027-01-02, in desktop 99's run on arm64 (53279588549, part 8, OpenGL ES at 1.5x). The compositor's own code was the same as on main.

The check takes a picture, shows the resize areas, and compares. The first picture had a black pixel 5 points inside the right edge of the window behind, where the later ones have the window's blue. The points beside it were right.

Two explanations are possible, and neither is shown:

- The picture still held the pointer, which had just stood at that edge. Then only the check is at fault
- The window was wider than what its app had drawn so far, and the strip was black. Then people can see it while they resize a window

## Done when

- [ ] It is known whether the window was drawn with a black spot, or the check looked too early
- [ ] If the window was: repaired. If the check: it waits for what it looks at, without hiding a real black spot
- [ ] Many rounds are green on both processors

## Log

- 2027-01-02T09:55Z started
- 2027-01-02T09:55Z Read: the check is at fault by its own rule. In this setup a picture is the last frame drawn, and the grips' check asks for it without waiting for the frame after the pointer has left the edge. Repaired on kit/t3230-grips-check (d63eaa7d3a). Being proved on a hosted runner: old and new, each also with the pointer put at that edge just before.
- 2027-01-02T10:20Z Proved on a hosted runner, and the cause is NOT what was written above: the old check passes too, 4 of 4 rounds as it is and 4 of 4 with the pointer put at that edge just before (229 points a round, gh-53282532479). So the old check does not see the pointer there, and the black dot of 53279588549 is unexplained.
  - The check waits for the frame now (d63eaa7d3a). That is right in itself and goes into desktop 100, but it may not be the repair.
  - Next time it is seen: keep the picture, and read whether the window was wider than what its app had drawn.
