# The way back to the desktop (T107; D84, D575)

A proposal, before building. Code is as on the 87th build.

## Where it is taken
- **Key:** `Comp::key_does` (state.rs), in the filter given to the seat's `kb.input`. The filter runs before the focused surface and before any keyboard grab, so an intercepted key reaches neither. We offer no global to inhibit shortcuts or grab the keyboard (globals.rs): a client's only grab is a popup's.
- The branch stands before those that give keys to the launcher, the switcher, a menu, the typing method and a question (`is_locked || is_asked`, which would type it into a password question). After: reader switch, system keys, a waking or dark-screen press, VT keys, the lock (`is_locked`, `is_arriving`).
- The screen reader does not take it (`Reader::takes_first` leaves Command's keys).
- **The queue before it:** `key_input` holds keys behind a slow typing method. `is_way_out` already counts Escape, so no app's reading is waited for (`typing_reads_no_more`); the method can still cost up to `ENDED_AFTER` (2 s).
- **Escape:** `KeyFate::Dropped`, so `release_is_kept` keeps the release by key code, whichever key goes up first. A later `enter` lists forwarded keys only (Smithay), so it is not in it.
- **Swipe:** udev.rs hands swipes to `swipe_begins`; no client is sent one.
- What keeps an app from holding the keyboard itself: specs/32, section 5.

## What it does and keeps (way_back.rs)
- `Comp.shown: Option<Shown>`: the windows taken (bottom to top), who had the keyboard (`keyboard_had`), the number of the person's last press, and the movement (one `Spring`, 0 to 1).
- Every screen at once. Windows go to one desktop that no row has, `SHOWN`, as `MINIMIZED` (placed.rs). So place, order, size and mode stay; they get no input; their apps are told `suspended`; nothing waits for an app.
- First: `row_begins` (menus, the edge), `rows_rest`, `hold_leaves`, `release_input(all, None)`, `end_move_resize`, the launcher and a dock move end. Then the keyboard goes to nobody.
- A full-screen window keeps its mode. Away, it covers nothing (`front_fullscreen` looks at windows in sight), so bar and dock show. It is not resized twice.
- A question, its keyboard and its pointer stay: none of this is gated on `input_is_taken`, only on `desktop_is_covered` and `is_arriving`. The lock leaves the state as it is; unlocking shows the desktop.
- With the switcher up, Command-Escape only cancels the choice, as today.

## What ends the shown desktop (proposal; the owner decides)
The action again, or **a person's act that leads to a window**: a press in the dock, the switcher, a link or notification, another desktop, or a new window from a press made after the action. All windows come back, then that one comes forward. A window nobody asked for, or one asked for before the action, joins those away and asks for attention. So an app cannot bring itself back. Logging out ends it too.
- Alternative 1: only that window comes; the rest stay away until the action.
- Alternative 2: any new window ends it. Simpler, but an app could pull the person back.

## Changes
- **way_back.rs:** `is_key` (kept), `way_back` (toggle), show and hide, the movement. Personal setup keeps `personal_setup_puts_away`.
- **desktops.rs:** `SHOWN`; `desktop_of` reads it as the desktop in sight; `go_to_window`, `show_desktop` bring back first; `go_along` already keeps a dialog with its window. switcher.rs `switcher_bring` likewise; state.rs, where a window maps, applies the rule above.
- **swipe.rs:** `Toward::Elsewhere` becomes up and down; up (3 or 4 fingers) drives the spring and follows the fingers; past half at the lift, speed counted, it stays. Also with a button held (`row_is_free` then applies to sideways only). Down does nothing.
- **render.rs:** draws `SHOWN` while it moves, each window past the nearer side of its screen. Standard Move (0.4 s out, 0.3 s back); turns round midway; at once with reduced motion. No pointer on a moving window.
- **mode.rs:** no new logic: `take_out` cannot bring full screen back, so the action does not call it. It stays for the bar's button and a failed lock. The Control-Command press goes (`button_does`, `window_drag`, `window_modifiers`, decorations.rs), its move and resize with it; README, window-frames.md, check.md.

## Checks: test/steps/way_back.py
About 30 s pixman, 35 s gles (a guess). Full screen with lock and popup grab; a held pointer (hold-client); app stopped (SIGSTOP), also full screen and with a text field; question; dialog; Escape's press and release, Command first; locked and sign-in; twice quickly; two screens; window opened while shown, asked and not; swipe up (`test_swipe`); globals: no inhibit or grab offered. X11 full screen with `XGrabKeyboard` goes in test/x11/run.sh (its job; about 10 s more).
Red: each run once with its mechanism out (branch, `release_input`, `KeyFate`, spring turn, the rule at map); for inhibit, with such a global added.
The old press is used about 30 times in headless-check.py and in 3 step files: they need `take_out` by a test-only command, and the checks of its drag go.

## Unsure
- Keeping the full-screen mode while away: D575 says the app "leaves full screen". It does on screen; its app is told `suspended` only.
- Every screen or the pointer's only. A swipe down to bring back: not proposed.
- A window being moved from the dock: I would put it back, then show the desktop.
