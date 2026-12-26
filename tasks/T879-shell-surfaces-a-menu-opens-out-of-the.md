---
id: T879
title: Shell surfaces: a menu opens out of the menu bar
status: done
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T20:09Z
---

## Goal

A menu opens from a trigger in a piece of the desktop, as it does from an app's window.

The menu bar's own surface is 126 points tall, so a menu has to stand in a surface of its own. T535 does that for an ordinary window only.

Everything of the bar needs it: the system menu, the apps' menus, the Control Center, the sign of an app that keeps the screen on (T868).

## Done when

- [x] `Menu` works from a trigger inside a `<ShellSurface>`, with the interface it has in an app's window
- [x] The menu has the keyboard while it is open, though the bar itself never takes it, and gives it back to the window that had it
- [x] A press anywhere else closes it, on another window and on the desktop too; going along the bar with a menu open switches menus
- [x] Checks on our compositor, seen to fail without the change; a run read; changes.md; landed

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
- 2026-12-23T15:47Z The compositor's check without the fix (hosted run 51370623338): 15 FAIL on each renderer, all other steps pass. Confirmed on both:
  - a press outside a bar's menu leaves the keyboard on the bar, and the active window hears nothing;
  - the next title's menu, opened with the first one's press, is refused;
  - a bar destroyed with its menu left open keeps the keyboard and the pointer in a menu nobody sees;
  - with no window active, a menu opened and closed activates the one on top.
  - Two of the failing lines were the check's own mistakes (it read the feed's old lines again, and it counted a dismissal told twice), corrected.
  - Pushed with main merged in: the compositor's fix (0ac3bea4e), and kit's test app, check and documents (1c3d73dd7), not run yet.
- 2026-12-23T15:55Z The compositor's fix holds: hosted job gh-51373118699 on 4e1d378d5, step bar_menus and the six steps nearest to it, both renderers, 0 failed (15 lines of bar_menus failed on each without it).
  - A full desktop run is started on the head with the README's words.
  - The compile job of the renderer's patch is next in the build machine's line.
- 2026-12-23T16:06Z The compositor's half is done: desktop run 51374888295 on f90d26f6a, 118 steps, 3555 PASS, 0 FAIL. It can land ahead of the renderer's pin; the coordinator is told.
  - The renderer's patch did not compile: a wrong import (job 20261223-155618-a0ff). Corrected; the next try, 20261223-160206-9546, waits in the build machine's line.
- 2026-12-23T16:08Z The renderer's patch compiles against the pin 0a1cf38f6: our backend on Linux, and the renderer's shell crate for the macOS target (job 20261223-160206-9546; the patch as committed is 61f511fa8).
  - The compositor's half is read and taken by the coordinator; it lands ahead of the renderer's part.
  - Started: the first behavior job, 20261223-160817-c097, with the new part shell-menus and the seven parts beside it. No menu has been seen to open out of a bar yet.
- 2026-12-23T16:16Z A menu opens out of the bar: job 20261223-160817-c097, the part shell-menus twice, 11 PASS and 2 FAIL each time.
  - The case that mattered most holds: the bar taken away and made again, and a change of scale, with its menu open.
  - Fails: slide (the pointer on the next title does not open its menu; cause not known) and alive (the app's start line is not found; perhaps the check's own fault).
  - The seven parts beside it: 155 PASS, 0 FAIL. A job that looks into the two faults is started.
- 2026-12-23T16:27Z Merged main (the renderer's pin 432b3e09); the head is 72db13bf6. The proposed patch applies to that pin as it is.
  - The slide's fault is in our backend, not in the renderer's patch: the live areas over the titles hear the pointer while the button is held, and nothing once it is released, when the catcher of outside presses is added under them. A job with four variants of that is started.
  - The other fault (alive) was the check's: a line an app prints before render() is lost, because its console is joined to standard error only then. The check now counts the starts the compositor logs.
- 2026-12-23T16:38Z The compositor's half on the merge with main (72db13bf6): hosted job gh-51382625333, bar_menus and the seven steps nearest to it, popup_parents among them, both renderers, 0 failed.
  - The variants of the catcher run on a hosted runner, with the coordinator's word (gh-51383226004); the build machine had no room.
- 2026-12-23T16:55Z The slide's cause is found, and it is not where the last entry put it: a menu's surface is 24 points larger on each side for its shadow and takes the pointer there too, so the first menu's margin covers the bar's next title.
  - How it showed: a menu opened from the second title leaves most of the first one free, and sliding back works.
  - A second small patch for the renderer is proposed: kit/patches/rune/proposed/popup-shadow-takes-no-input.patch. Not compiled yet; hosted job gh-51387719530 builds it on the fork's work branch and runs the checks.
  - The check alive passes: the bar's process was started once through all of it (gh-51383226004, four runs).
  - The head is e3bab3b71, merged with tonight's batch on main.
- 2026-12-23T17:21Z The slide works with the renderer's second patch (popup-shadow-takes-no-input): hosted job gh-51389254699 on the fork's work branch with it, shell-menus twice, 13 PASS and 0 FAIL each; the seven parts beside it 158 PASS, 0 FAIL, 1 KNOWN (T577).
  - Without the patch slide failed in all 8 runs before.
  - The head is d04569415. Ready from my side for the joint tree; the full runs are the coordinator's.
  - Not run: the backend's unit tests and clippy on this branch, the bar on the CPU painter, a real GPU. A picture of the open menu is made next.
- 2026-12-23T17:33Z The backend's unit tests pass on the branch (42, gh-51393218747), and shell-menus once more (13 PASS, 0 FAIL).
  - Two pictures of the bar's open menu were looked at, light, scale 1: place, corners, shadow and rows are right, the material is opaque.
  - Light and dark at scale 1 and 2 are being made (gh-51395560442).
- 2026-12-23T17:42Z The bar's open menu was looked at in light and dark, at scale 1 and 2 (gh-51395560442). Place, corners, shadow and rows are right.
  - One fault: the menu's material is not opaque, as the last entry said. About 5% of what lies under it shows through, a window's text included.
  - The design asked for an opaque form until the compositor blurs behind popups, and that part was never built. It is the same for every menu in a surface of its own (T535).
  - The documents are corrected. Whether it holds the landing back is with the coordinator.
- 2026-12-23T18:02Z The menu's material is opaque in a surface of its own (3afd6a53a): the same pixel over the dark desktop and over the white window, light and dark. Hosted job gh-51398791499: shell-menus 14 PASS, 0 FAIL; three parts beside it 110 PASS, 0 FAIL, 1 KNOWN (T577).
  - The menu's height was a point off in the first menu after a change of scale. The fix is a one-line renderer patch, for the next pin.
  - Seen beside it, not the menu's: after a change to scale 2 a window ends taller than the screen has room for. Told to the coordinator.
- 2026-12-23T18:34Z checked: `Menu` works from a trigger inside a `<ShellSurface>`, with the interface it has in an app's window
- 2026-12-23T18:34Z checked: The menu has the keyboard while it is open, though the bar itself never takes it, and gives it back to the window that had it
- 2026-12-23T18:34Z Items 1 and 2 are shown by the part shell-menus: opens, keys, press, escape, outside, title, bar, alone (joint run 51398035679, 13 PASS).
  - Item 3: going along the bar is shown by slide and side, a press on a window by outside. A press on the desktop is checked by the compositor's bar_menus with a probe client only; shell-menus gets that check with our own Menu in its next job.
- 2026-12-23T18:54Z checked: A press anywhere else closes it, on another window and on the desktop too; going along the bar with a menu open switches menus
- 2026-12-23T18:54Z Item 3: a press on the desktop closes a bar's menu, now also with our own Menu: shell-menus.desktop (gh-51408385395). It lands with T535's branch kit/d-screen-readers.
- 2026-12-23T20:09Z checked: Checks on our compositor, seen to fail without the change; a run read; changes.md; landed
- 2026-12-23T20:09Z done

## Result

On main in c57e6e201 with its last check (a menu's size after a change of scale), the rest earlier on 2026-12-23; kit run 51420238207 and desktop run 51420244117, read job by job (Linux arm64 and macOS).
