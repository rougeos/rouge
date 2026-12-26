---
id: T1639
title: Full screen: the menu bar comes down when the pointer is at the top, games included
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T16:56Z
parent: T109
---

## Goal

Over an app in full screen the menu bar comes down when the pointer is at the very top of the screen, whatever the app is.

The owner, 2026-12-26, on T1276: "on mac even fullscreen apps still show the menu bar on auto-hide when the cursor is all the way to the top. I think we could use the same logic (even for games, it's annoying when some programs prevent you from interacting with core OS features)."

It is a second way back beside the one key that always leads to the desktop (T107), and part of the rule that nobody can get stuck in an app (T109).

To settle on a page of one screen first:

- How long the pointer rests at the top, or how far it goes on pushing, before the bar comes, so that an app's own controls at the top edge stay usable.
- The app's own title bar and the menus under the bar, as on a Mac.
- A game that has taken the pointer: it has no place on the screen then. What pushing upwards means there, or whether only the key leads back.
- The app goes on drawing below the bar, at its own size.
- What it costs: a full screen app that the card shows directly is drawn by us for as long as the bar is down.
- Touchpad gestures and several screens.

## Done when

- [ ] A page of one screen says when the bar comes and goes, over ordinary apps and over a game that holds the pointer
- [ ] The owner has seen it move and said that it is right
- [ ] Checked on our compositor: an app in full screen cannot keep the bar away, and gets no press that was meant for it
- [ ] A decision record, as it is a rule for every app

## Log

- 2026-12-26T16:31Z started
- 2026-12-26T16:31Z The page of one screen is written (desktop/compositor/docs/proposals/menu-bar-over-full-screen.md, on kit/t1552-nobody-there until it lands).
  - Proposed: the bar comes after 0.15 seconds with the pointer on the top row, slides over the app without telling it, goes 0.3 seconds after the pointer has left, and holds a button that leaves full screen.
  - In a game that holds the pointer, the key that always leads back brings the bar.
  - Next: a preview to try, then the owner's round.
- 2026-12-26T16:32Z started
- 2026-12-26T16:41Z Preview built on kit/t1639-full-screen-bar (dbc421dba): the desktop prototype's black bar over a film, a library and a game. Off-screen pictures look right; next the movement on a hosted runner.
- 2026-12-26T16:56Z The preview's movement was read on a hosted runner: 29 of 29 in a plain window (gh-51977950258) and 9 of 9 in the focused canvas, zoomed too (gh-51978399656). With Reduce Motion the bar lands at once, without a fade. Sent to the coordinator to look at.
