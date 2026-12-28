---
id: D271
title: The desktop's corners are rounded by default, as a window's are
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/02-desktop-environment.md
---

# D271: The desktop's corners are rounded by default, as a window's are

The wallpaper and the windows sit in an area under the menu bar whose corners are rounded, black outside them. This is on by default, with the radius that windows have: 18 points, with continuous curvature.

**Status:** decided by the owner on 2026-12-28, in task T431. They are on by default since the same day; a configuration file can still set another radius, or 0 for none.

## Context

The owner asked for it on 2026-12-21:

> I'd love to have an early version of the menu bar + the rounded corners on the wallpaper.

A window dragged into a corner must be cut by the same curve, so the compositor draws the corners over the wallpaper and the windows. It was built switched off, so that the owner could settle the radius on a laptop.

## The decision

After trying the test computer, the owner said to turn the corners on by default, with the radius already picked for windows, and not to wait for a trial on the laptop. The task keeps this as it was passed on, not in the owner's own words.

About a film or a game that fills the screen, the owner said on the same day, in task T1639:

> the rounder corners should also apply in full screen (we might make it a setting later, but not for now).

So full screen is to have the corners too. That part is in a design round of its own, and until it is built a window that fills the screen is drawn whole.

The lock screen's cover and the sign-in screen are drawn whole. The first setup of a computer has the corners, as the desktop does. These three are the coordinator's rulings.

## Options considered

- **Off until the radius is tried on the laptop,** which was the state before.
- **On by default with the windows' radius.** Chosen.

## Why

The owner gave no reason beyond the wish for the look.

## What it costs

- Films and games that fill the screen will need the desktop to draw each of their pictures itself once the corners are there too, which costs a little battery.
- The radius was not tried on the laptop before it became the default.

## Open

- A setting for the corners in full screen: maybe later.

## Links

- [02-desktop-environment.md](../specs/02-desktop-environment.md)
- [D62](D062-design-language-first-choices.md): continuous-curvature corners
- [D207](D207-notifications-top-end-and-a-column-on-black.md): the column on black beside this area
