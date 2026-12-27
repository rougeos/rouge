---
id: D254
title: A window opens and closes with the standard motion, every app's alike
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D62, D229]
specs:
  - specs/02-desktop-environment.md
  - desktop/compositor/docs/proposals/window-motion.md
---

# D254: A window opens and closes with the standard motion, every app's alike

A window that opens fades in as it grows from 96% of its size, about its center, in a quarter of a second. One that closes goes back the same way in a fifth of a second. There is no bounce. The desktop draws it, so it is the same for every app, ours or not. With Reduce Motion on, a window only fades.

**Status:** decided on 2026-12-27 by the owner, in the design round of task T1116. How a window is minimized is not part of it: that has a round of its own (T1941).

## Context

A window used to be there at once and gone at once. The owner asked for an animation and compared several in a preview of the desktop. Two things stood beside the look:

- D62 says that nothing has an entrance animation by default. Windows are a named exception from here on.
- D230 says that a window is never shown blank. So the animation starts with the window's first real picture, and nothing waits for it.

## What was considered

In the preview, each with its values open to change:

- **None:** as before.
- **Standard:** the motion our panels already have (D229, "Appear").
- **Fade and scale**, with values of its own.
- **Top first, by a tilt or by a stretch:** the window's upper edge arrives before its lower one.
- **Glide:** the window travels a short way as it appears.
- **From the dock:** the window comes out of its app's icon.

The agent's advice was the tilt out of the dock's icon for a window opened from the dock, and the standard motion for all others.

## Decision and reasons

The owner: "Let's go with the standard animation. We will need work on the minimize animation though."

No reason was given beyond the look itself. What follows from the choice is that a window moves as the rest of the system does, and that it does not matter where it was opened from.

## What it costs

- A fade from nothing shows the content a little later: a window is about 7% visible in its first picture, and half visible after 67 milliseconds. The page on the compositor's motion had advised against a fade from nothing for this reason.
- The keyboard and the pointer do not wait: they have the window from its first picture. A person can type into a window that is not fully visible yet.
- What is seen while a window closes is its last picture, kept by the desktop for that fifth of a second.
- Some windows still come and go at once: a full-screen one, one that nobody could see, any while the screen is locked, and those of a screen whose desktops are moving.
- An app must not animate its own window as it opens or closes: the two would be seen on top of each other.

## Links

- [D62](D062-design-language-first-choices.md): the first choices for the design
- [D229](D229-motion-standard.md): the standard motion
- [D230](D230-no-window-opens-blank.md): no window opens blank
- [How the compositor draws it](../desktop/compositor/docs/proposals/window-motion.md)
