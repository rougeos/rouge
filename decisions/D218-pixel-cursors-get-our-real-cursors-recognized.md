---
id: D218
title: A program that sends a cursor as pixels gets our real cursors as a bitmap theme, and the compositor recognizes them and draws the vector one
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D83]
specs:
  - desktop/compositor/README.md
  - specs/02-desktop-environment.md
---

# D218: Pixel cursors get our real cursors, recognized

The image carries a cursor theme of our own, made of real bitmaps rendered from our vector
cursors. The compositor recognizes a picture from that theme by its exact pixels and draws the
vector cursor in its place. Both are built now, not one after the other.

**Status:** decided on 2026-12-21 by the owner, answering task T106. It refines
[D83](D083-cursors-are-vector-drawings-the-compositor-draws.md) and closes question Q98. The
owner's own first idea for Q98, a theme of colored squares, is not taken (below).

## Context

D83 decided that cursors on our desktop are vector drawings the compositor draws at each
display's scale, that a program chooses a kind by name, and that a program which sends a picture
of a standard cursor is recognized and gets the vector one. How the recognition would work was
left open as Q98. The owner had proposed a way on 2026-12-17: "can we provide a set that's
actually very easy to identify squares (like red square, blue square, etc) and we detect if it's
one of the known cursors and just draw the SVG version in that case?"

Before building, the compositor's agent measured what programs really send (task T106), with
GTK 3, GTK 4, Qt 6 and SDL 3 against our compositor at scales 1, 1.5 and 2, and by reading the
sources of the common toolkits and of the X server for Wayland:

- Current toolkits name their cursor and send no pixels. They already get the vector set.
- Programs that still send pixels: every X11 program, GTK 3 for its old cursor names and before
  3.24.49, Qt before 6.6, SDL 2 before 2.32, and older Chromium and Electron.
- With no cursor theme on the image, which was the case, such a program shows a 10 by 16 pixel
  two-color arrow, half size on a 2x display.
- Nothing rescales a theme's pictures on the way to the compositor: a toolkit picks the theme's
  nearest size and sends that picture unchanged. The one exception found is an option of the X
  cursor library that is off by default.

## Options considered

1. Our real cursors as a bitmap theme on the image (24, 36, 48 and 72 pixels), with no change
   to the compositor; recognition added later, only if the blur at 1.5 or the busy cursor's
   rate were found to matter. This was the coordinator's recommendation.
2. The same theme, and recognition built right away: crisp cursors at 1.5 and busy cursors
   turning at the display's rate for these programs too. It changes what the compositor draws
   for a client, so it is read by two outside reviewers before it merges.
3. Colored squares as the theme, recognized and replaced, as first proposed.

## The decision

The owner chose option 2.

## Why

The owner gave no reason beyond the choice. What the option says for itself is its description
above: such programs get the same crisp cursor and the same smooth busy cursor as every other.

Why squares were not recommended (the agent's and the coordinator's reasons, from the
measurement): pictures arrive exact, so recognition does not need them; and wherever recognition
misses (an app container that brings its own copy of a theme, a size we did not ship, a program
that draws the theme's cursor inside its own window), a person would see a colored square,
where a real bitmap that is missed still looks like our cursor.

## What it costs, and what is accepted

- A cursor theme is one more thing the image carries and keeps in step with the vector set: the
  bitmaps and what the compositor recognizes must come from the same drawings.
- Recognition is a change to what the compositor draws on a client's behalf, in a path every
  program can reach. It gets the two outside readings such a change gets, before it merges.
- A picture that is not recognized (a container's own theme, a rescaled picture) is drawn as
  the program sent it. That is accepted: it is still a cursor.
- An app's own, non-standard cursor is drawn as sent, as D83 already says.

## Links

- Refines [D83](D083-cursors-are-vector-drawings-the-compositor-draws.md); closes Q98.
- Task T106 (the measurement, the theme and the recognition). The theme's files are installed
  by an element of the base system's image.
- The compositor's pointer: `desktop/compositor/README.md` and `desktop/compositor/docs/cursors.md`.
