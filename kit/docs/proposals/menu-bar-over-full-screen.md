# The menu bar over an app in full screen

One page of rules for task T1639 (decision [D488](../../../decisions/D488-the-menu-bar-comes-down-over-full-screen.md)),
2026-12-31. The owner tried the preview and said to ship it. Built in the compositor
(`desktop/compositor/src/full_screen_bar.rs`); apps are asked nothing and told nothing, and there is no new
protocol, service or privilege.

## When it comes and goes

- **At the top.** The pointer arrives on the screen's top row and stays 0.15 s. The bar comes down (0.4 s; black,
  with the two top corners hung from it) and crops the app, whose picture, size and state do not change.
- **Before the wait is over** a press at the top is the app's, and the bar does not come until the pointer arrives
  again. So an app's own controls at the top edge stay usable.
- **A drag** brings nothing: no coming while a button is held or something is dragged, nor when it is let go there.
- **It goes** 0.3 s after the pointer has left it, or at once at a press in the app. It stays while a menu of its is
  open, wherever the pointer is.
- **By key** (Control-Escape, T1790) it comes with the menu under the app's name open. Arrows move along the menus, Escape or the same key
  closes, and as the menu closes the bar goes and the app has the keyboard again. So in a game too.
- **A game that has taken the pointer** (T1672) has no place on the screen: only the key brings the bar.
- **A touchpad** is a pointer here; no gesture of its own.
- **Reduce Motion:** there at once, and gone at once.
- **Several screens:** the bar is on one screen, the main one, and comes only there: by the pointer at that screen's
  top. The key brings it down over a full screen window of that screen.
- **The lock, a question of the system:** away at once, and not back by itself.

## What an app cannot do

- **Keep it away.** It hangs over hung apps, apps that hold a grab or hide the pointer, and apps of any toolkit. An
  app that leaves full screen and takes it again changes nothing.
- **Get a press meant for it.** While it is out its strip at the top gives no app a press, also where the bar itself
  takes none.

## The corners, and what direct scan-out costs

The desktop's four corners lie over a full screen app too, so the compositor composes each of its frames. While
game mode is on (D441) there are none, so that a game's pictures can go straight to the screen. The bar over the app
also means composing; the app's own picture is the screen's again within a frame or two of the bar's going.

## Not in it

The dock, the app's own title bar (T2366), touch screens, and the Control Center: a press on the clock over a full
screen app opens nothing, as the desktop's edge does not move over one.
