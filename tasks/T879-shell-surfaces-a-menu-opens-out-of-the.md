---
id: T879
title: Shell surfaces: a menu opens out of the menu bar
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T15:35Z
---

## Goal

A menu opens from a trigger in a piece of the desktop, as it does from an app's window.

The menu bar's own surface is 126 points tall, so a menu has to stand in a surface of its own. T535 does that for an ordinary window only.

Everything of the bar needs it: the system menu, the apps' menus, the Control Center, the sign of an app that keeps the screen on (T868).

## Done when

- [ ] `Menu` works from a trigger inside a `<ShellSurface>`, with the interface it has in an app's window
- [ ] The menu has the keyboard while it is open, though the bar itself never takes it, and gives it back to the window that had it
- [ ] A press anywhere else closes it, on another window and on the desktop too; going along the bar with a menu open switches menus
- [ ] Checks on our compositor, seen to fail without the change; a run read; changes.md; landed

## Log

- 2026-12-23T15:09Z started
- 2026-12-23T15:09Z Rulings by the coordinator (#6611, #6618), before any code:
  - In a <ShellSurface> a menu always opens in a surface of its own, whatever KIT_OVERLAY_SURFACES says for windows. Accepted for the first version: a screen reader does not read it yet, and its material is opaque until T530's blur covers popups. Both go into kit/docs/shell-surfaces.md.
  - Opening by a key is not in the first version; the design says how it will be done.
  - The renderer needs a patch, a popup whose parent is a layer surface, under kit/patches/rune/proposed/.
  - Reading the renderer now. Code starts on a branch from main.
- 2026-12-23T15:10Z The plan is written, kit/docs/proposals/overlay-surfaces.md section 17, on kit/t879-bar-menus (from main, [skip ci]). All of it from reading, nothing run:
  - The compositor allows it today; it lacks a check with a popup from a layer surface.
  - The renderer: popups and layer surfaces share one connection, so its popup host needs a second kind of parent (bind_overlay): the layer surface's get_popup, the press its own input code keeps, its size and scale. Popups go before their parent does.
  - Our backend: binds to the shell surface once it is shown; the popup path is always on there.
  - To see when it runs: going along the bar with a menu open (the serial, the press-catching layer, the keyboard between two menus).
  - Opened by a key: later; the right comes from the piece's file, keys = system.
  - Next: the renderer's patch.
- 2026-12-23T15:24Z The coordinator accepted the plan (section 17). The renderer's patch is being written against the pin.
  - A layer surface's presses already reach the renderer's one record of input, so no code of its own is needed for the serial.
  - The renderer itself ends a surface's popups just before the surface goes, whatever ends it, so a bar hidden or made again with its menu open does not depend on the app.
- 2026-12-23T15:25Z The renderer's patch is written and pushed on kit/t879-bar-menus (popup-of-layer.patch, a059e07aa). It applies to the pin and is not compiled yet: the build machine has 14 GB free and wants 15 for a run, which the coordinator knows.
  - Our backend's half is next meanwhile.
- 2026-12-23T15:30Z Our backend's half is written, not compiled: in a shell surface every anchored overlay opens in a popup of the layer surface, whatever the switch says; the popups go before the surface is hidden.
  - Found while writing it: a menu bar's live areas over its titles are inside the open menu's overlay but stand on the bar. In a popup they had nothing to stand on. They now stay in the window, above what catches a press outside.
  - Found by reading the compositor, to be proved by a check first: a press outside a bar's menu seems to leave the keyboard on the bar, which never takes it, instead of the window that had it.
  - The build machine has room again: the compile of the renderer's patch and of this half goes there in one job.
- 2026-12-23T15:31Z Pushed: our backend's half, with main merged in (f49503401). Its compile, together with the renderer's patch on Linux and for macOS, is job 20261223-153053-8083 on the build machine. Next, meanwhile: the compositor's check of a menu out of a bar.
- 2026-12-23T15:35Z The compositor's check of a menu out of a bar is written (step bar_menus: opened, closed by its app, a press outside, title to title, a change of scale, the bar destroyed and made again with its menu open, no window active, the bar's process gone). Pushed without the compositor's fix first, with a hosted desktop run on it, to see what really fails. The fix is written and waits for that result.
  - The compile job of the renderer's patch is about 13th in the build machine's line.
