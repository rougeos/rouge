# The menu bar over an app in full screen

A proposal of one screen for task T1639, 2026-12-26, with the owner's answers of 2026-12-27 and 28. Nothing of it is built in
the compositor. A preview to try is on the canvas, under Prototypes, Desktop.

The owner, 2026-12-26: "on mac even fullscreen apps still show the menu bar on auto-hide when the cursor is all the
way to the top. I think we could use the same logic (even for games, it's annoying when some programs prevent you
from interacting with core OS features)."

**Today** a window in full screen covers the bar, and the pointer at the top edge is the app's.

## What the owner said of the look and of games

Of how the bar comes (2026-12-27, choosing that it covers the app's top):

> This will work like the notification center: the rounded corners of the desktop come down, cropping the content
> instead of moving it.

Of the corners (2026-12-28):

> the rounder corners should also apply in full screen (we might make it a setting later, but not for now).

Of games (2026-12-27):

> I agree we need a key. That key can also work outside of fullscreen mode, to maybe open the first menu to the left,
> so that left right up down keyboard nav is easy from there, and ESC closes the menu and restores focus where it was.

> For games: if it has a cursor we could keep it working when pushing at the top. When no cursor (FPS) only the
> shortcut keys would work.

## What is proposed

- **It comes** when the pointer is on the top row of the screen and stays there for 0.15 seconds, pushing on or not.
  An app's own controls at the top stay usable: a press before that is the app's, and one point lower nothing comes.
  It does not come while a button is held, so that a drag or a selection that ends at the edge is left alone.
- **The desktop's rounded corners stay over an app in full screen.** All four, with the bar away too.
- **It comes down over the app, with the top two corners under it.** The app's picture stands still at its full size:
  the black bar and the two corners, as one thing, come down from the top edge and crop it. When the bar goes, the
  corners go up with it, to the screen's top. The radius and the movement are the notification center's. With reduced
  motion nothing travels: bar and corners fade where they are, in 180 ms at most.
- **The app is not told,** keeps its size, and goes on drawing under the bar. As the bar comes under the pointer, the
  pointer leaves the app, and from then on no press there reaches it.
- **It goes** 0.3 seconds after the pointer has left it, or at a press in the app. It stays while one of its menus or
  panels is open.
- **A key brings it too** (T1790; which key is open), in full screen or not: the bar comes with the app's own menu
  open, the one under its name (Film, for a film), and the first item chosen, in a game too. Left and right go along the menus, up and down within one, and Escape closes it: the bar
  goes and the keyboard is back where it was. The preview stands Control and the period in for it.
- **It holds a way out.** At its left end, before the app's menus, is the button that leaves full screen. So nobody has
  to know a key for it.
- **No app can keep it away.** It asks nothing of the app, so it also comes over one that hangs, one of any toolkit,
  and one that hides the pointer (the pointer is shown again with the bar). No interface tells the app that it is there.
- **On several screens** it comes on the one with the pointer.

## Games

A game that only shows a pointer (most strategy games) is as any app: the bar comes at the top.

A game that takes the pointer (most shooters; T1672, not built) has no "at the top": each movement of the mouse turns
the view, and pushing it forward is looking up. There **only the key that always leads back (T107)** brings the bar. It
gives the pointer back with the game still on the screen, and a press in the game gives the pointer to the game again.

A long push upward is not used: it would come up in the middle of play.

## What it costs

The card can show a full screen app's picture as it is, with nothing drawn by us. The corners lie over that picture
for as long as the app is in full screen, so we draw each of its frames ourselves: the app's whole picture into a
buffer of ours, and over it the four corner pictures and, while it is down, the bar. That is one more pass over the
whole screen for each frame of a film or a game, in power and in time, and one more place where a frame may come late.
Whether the card can lay the corner pictures over the app's by itself, and so spare the pass, has not been tried. A
setting that leaves the corners out in full screen, which the owner may want later, would also spare it. The bar is
black, so nothing is blurred behind it. The corner pictures are the desktop's own (`corners.rs`), which today are left
out over a full screen window.

## Not in it

- **The dock** at the bottom edge. Nothing was said of it, and games use the bottom edge more.
- **The app's own title bar.** On a Mac it comes down with the menu bar. Here the button above does what it is for.
- **Touch screens,** which need a gesture of their own (T107 again).

## Still open

1. Whether the movement in the preview is the one meant.
2. Whether it comes too soon or too late at 0.15 seconds.
