# The menu bar over an app in full screen

A proposal of one screen for task T1639, 2026-12-26. Nothing here is built, and the owner has not seen it move.

The owner, 2026-12-26: "on mac even fullscreen apps still show the menu bar on auto-hide when the cursor is all the
way to the top. I think we could use the same logic (even for games, it's annoying when some programs prevent you
from interacting with core OS features)."

**Today** a window in full screen covers the bar, and the pointer at the top edge is the app's.

## What is proposed

- **It comes** when the pointer is on the top row of the screen and stays there for 0.15 seconds, pushing on or not.
  An app's own controls at the top stay usable: a press before that is the app's, and one point lower nothing comes.
  It does not come while a button is held, so that a drag or a selection that ends at the edge is left alone.
- **It slides down over the app.** The app is not told, keeps its size, and goes on drawing below it. As the bar comes
  under the pointer, the pointer leaves the app, and from then on no press there reaches it.
- **It goes** 0.3 seconds after the pointer has left it, or at a press in the app. It stays while one of its menus or
  panels is open.
- **It holds a way out.** At its left end, before the app's menus, is the button that leaves full screen. So nobody has
  to know a key for it.
- **No app can keep it away.** It asks nothing of the app, so it also comes over one that hangs, one of any toolkit,
  and one that hides the pointer (the pointer is shown again with the bar). No interface tells the app that it is there.
- **On several screens** it comes on the one with the pointer.

## A game that holds the pointer

A 3D game takes the mouse's own movement, and the pointer has no place on the screen then (T1672, not built). So there
is no "at the top", and pushing the mouse upward is looking at the sky. Two ways:

1. **Proposed: the key that always leads back (T107) is the way there.** Pressed in such a game, it gives the pointer
   back and brings the bar at once, with the game still on the screen. A press in the game gives it the pointer again.
2. A long push upward counts as well. It needs no key, but it would come up in the middle of games that turn by
   mouse, and each game would need its own patience.

In a game that only shows a pointer (most strategy games), the bar comes as over any app.

## What it costs

- A full screen app whose picture the card shows directly is drawn by us while the bar is down, and shown directly
  again after. Both changes are to be seen without a flash; that is part of the check.
- The bar's material blurs what is behind it, on each frame of a film. That is measured when it is built, and counts
  toward the desktop's own 4.2 ms of a frame.

## Not in it

- **The dock** at the bottom edge. Nothing was said of it, and games use the bottom edge more.
- **The app's own title bar.** On a Mac it comes down with the menu bar. Here the button above does what it is for.
- **Touch screens,** which need a gesture of their own (T107 again).

## Questions for the owner, with a preview

1. Whether it comes too soon or too late at 0.15 seconds.
2. Whether the button that leaves full screen is wanted in the bar, and how it looks there.
3. The game that holds the pointer: the key only, or the long push too.
