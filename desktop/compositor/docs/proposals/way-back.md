# The way back to the desktop (T107; D84, D575)

What is built (step one), and what is left. Accepted by the coordinator; the owner sees it with the movement.

## Where it is taken
- **Key:** `Comp::key_does` (state.rs), in the filter given to the seat's `kb.input`. The filter runs before the focused surface and before any keyboard grab, so an intercepted key reaches neither. We offer no global to inhibit shortcuts or grab the keyboard (globals.rs): a client's only grab is a popup's.
- The branch stands before those that give keys to the launcher, the switcher, a menu, the typing method and a question (`is_locked || is_asked`, which would type it into a password question). After: reader switch, system keys, a waking or dark-screen press, VT keys, the lock (`is_locked`, `is_arriving`).
- The screen reader does not take it (`Reader::takes_first` leaves Command's keys).
- **The queue before it:** the key is seen as it arrives (`is_way_back_arriving`, with what still waits counted), and what waits for a typing method or an app is done there and then, as before any shortcut. No answer is waited for.
- **Escape:** `KeyFate::Dropped`, so `release_is_kept` keeps the release by key code, whichever key goes up first. A later `enter` lists forwarded keys only (Smithay), so it is not in it.
- **Swipe:** udev.rs hands swipes to `swipe_begins`; no client is sent one.
- What keeps an app from holding the keyboard itself: specs/32, section 5.

## What it does and keeps (way_back.rs)
- `Comp.shown: Option<Shown>`: the windows taken (bottom to top), who had the keyboard (`keyboard_had`), the number of the person's last press, and the movement (one `Spring`, 0 to 1).
- Every screen at once. Windows go to one desktop that no row has, `SHOWN`, as `MINIMIZED` (placed.rs). So place, order, size and mode stay; they get no input; their apps are told `suspended`; nothing waits for an app.
- First: `row_begins` (menus, the edge), `rows_rest`, `hold_leaves`, `release_input(all, None)`, `end_move_resize`, the launcher and a dock move end. Then the keyboard goes to nobody.
- A full-screen window keeps its mode while away. It is out of full screen on the screen and its app is told `suspended` only: that is how the same action brings everything back.
- A question, its keyboard and its pointer stay: none of this is gated on `input_is_taken`, only on `desktop_is_covered` and `is_arriving`. The lock leaves the state as it is; unlocking shows the desktop.
- With the switcher up, Command-Escape only cancels the choice, as today.

## What ends the shown desktop (the owner sees it with the movement)
The action again, or **a person's act that leads to a window**: a press in the dock, the switcher, a link or notification, another desktop, or a new window from a press made after the action. All windows come back, then that one comes forward. A window nobody asked for, or one asked for before the action, joins those away and asks for attention. So an app cannot bring itself back. Logging out ends it too.
- Alternative 1: only that window comes; the rest stay away until the action.
- Alternative 2: any new window ends it. Simpler, but an app could pull the person back.

## Changes
- **way_back.rs:** `is_key` (kept), `way_back` (toggle), show and hide, the movement. Personal setup keeps `personal_setup_puts_away`.
- **desktops.rs:** `SHOWN`; `desktop_of` reads it as the desktop in sight; `go_to_window`, `show_desktop` bring back first; `go_along` already keeps a dialog with its window. switcher.rs `switcher_bring` likewise; state.rs, where a window maps, applies the rule above.
- **swipe.rs:** `Toward::Elsewhere` becomes up and down; up (3 or 4 fingers) drives the spring and follows the fingers; past half at the lift, speed counted, it stays. Also with a button held (`row_is_free` then applies to sideways only). Down does nothing.
- **Drawing:** a window that slides has its place plus a slide (`drawn_location`, placed.rs); only the drawing reads it. Each goes past the nearer side of its screen. Standard Move (0.4 s out, 0.3 s back); turns round midway; at once with reduced motion. No pointer on a moving window.
- **mode.rs:** no new logic: `take_out` cannot bring full screen back, so the action does not call it. It stays for the bar's button and a failed lock. The Control-Command press goes (`button_does`, `window_drag`, `window_modifiers`, decorations.rs), its move and resize with it; README, window-frames.md, check.md.

## Personal setup
The key puts it away; a swipe up does nothing while it covers the desktop.

## Checks: test/steps/way_back.py
Full screen with a locked pointer; a menu's grab; an app that is stopped and in full screen, up to ending it from the dock; a typing method that is stopped; a question of the system; the lock; Escape's press and release, Command first; twice quickly and turned round; two screens; windows opened while shown; swipes; the session's end. An X11 app in full screen that grabbed the keyboard: test/x11/way.py, in run.sh. 44 s on each renderer.

## Left
- Step two: the Control-Command press goes.
- Not built: a swipe down, touch screens.
