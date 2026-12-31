---
id: D488
title: The menu bar comes down over an app in full screen, and no app can keep it away
status: decided
date: 2026-12-31
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D202]
specs:
  - specs/open-questions.md
---

# D488: The menu bar over an app in full screen

Over an app in full screen the menu bar comes down when the pointer rests at the top edge, or at the menu's key, and
crops the app without telling it. No app can keep it away. The desktop's rounded corners lie over a full screen app
too, except while game mode is on.

**Status:** decided on 2026-12-31 by the owner, who tried the preview of task T1639 ("Logic and key all are good.
Ship it."). The rule for game mode is the coordinator's, told to the owner with the same question.

## Context

A window in full screen covered the menu bar, and the pointer at the top edge was the app's. The owner asked for the
bar there as on a Mac, "even for games, it's annoying when some programs prevent you from interacting with core OS
features". It is a second way back beside the key that always leads to the desktop, and part of the rule that nobody
can get stuck in an app.

## What was decided

1. **The top edge.** After 0.15 s the black bar comes down over the app, with the two top corners under it. The
   app's picture stands still. The bar goes when the pointer leaves it and no menu is open.
2. **Games.** An app that shows a pointer, a game too, has the bar at the top. One that has taken the pointer has
   it by the key only.
3. **The key** (Control-Escape) brings the bar with the menu under the app's name open, in full screen and in a game too. Escape closes,
   the bar goes, and the app has the keyboard and its hold of the pointer back.
4. **The corners** are there in full screen too. While game mode is on there are none, so that a game's pictures can
   go straight to the screen.
5. **With Reduce Motion** the bar is there at once.

6. **A button** before the app's name leaves full screen.

The times and the movement are the preview's; the page is
[menu-bar-over-full-screen](../kit/docs/proposals/menu-bar-over-full-screen.md).

## The options

- The app moves down with the bar, or the bar covers the app's top. The owner chose covering, "like the notification
  center".
- In a game without a pointer: the key only (chosen), or also a long push upward. A push would come up in the middle
  of play.
- The corners in full screen: always, never, or all but in game mode (chosen). The owner asked for the corners; the
  exception keeps a game's speed.

## What it costs

- Outside game mode the compositor composes every frame of a film or a game, in power and in time, because of the
  corners over it.
- An app cannot have the top row of the screen to itself for longer than 0.15 s of a resting pointer.
- A setting to leave the corners out in full screen may follow; the owner does not want it now.
