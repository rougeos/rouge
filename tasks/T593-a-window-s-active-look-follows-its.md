---
id: T593
title: A window's active look follows its activated state on Wayland
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T10:54Z
---

## Goal

A window's active look (its title bar, its selection colors) follows the keyboard's enter and leave, because that is all the renderer reports on Wayland. The window's own activated state, which the compositor sends with each configure, is parsed by the renderer and handed to nobody.

The two differ whenever a popup of the window holds the keyboard: the window is still the active one but has no keyboard. Today the backend covers that with a rule of its own (active while its popup holds the keyboard), and a popup dismissed because another app took over leaves it with no event at all. Found by the menus agent on 2026-12-23 (T535).

On our compositor the keyboard's events say the truth once the popup keyboard fix (T583) is in. On other compositors, where our apps will also run, they do not.

The cure is a patch to our renderer fork: the Wayland window reports a change of its activated state as an event of its own, apart from the keyboard's focus, and the backend draws the look from it. macOS needs nothing: its key-window notifications already mean this.

## Done when

- [ ] The patch on the fork, with its row among the carried patches and a check that fails without it: a window whose popup was dismissed by another client taking the keyboard draws inactive, with no timer
- [ ] The backend's own rule for a popup holding the keyboard is removed; held keys and the caret still follow the keyboard
- [ ] Checked under our compositor and under the second compositor the checks use; changes.md says it if an app can notice

## Log

- 2026-12-23T10:43Z assigned: t535-overlay-surfaces
- 2026-12-23T10:43Z started
- 2026-12-23T10:45Z Read at main's pin of the renderer. The Wayland window already parses the activated state from each configure and drops it: only 'suspended' and the size become events.
  - Proposed to the coordinator: WindowEvent::Activated(bool), sent when the state changes, and App::on_activated for the app. A window not activated in its first configure sends nothing, so that no window opens with an inactive frame.
  - The patch is being written; the backend part waits for the coordinator's word.
- 2026-12-23T10:54Z The patch and the backend's part are written and pushed on kit/t593-activated-look; nothing is compiled yet.
  - The patch (kit/patches/rune/proposed/window-activated.patch, on the pin 0a1cf38f6) applies before and after T668's, checked both ways.
  - A window that opens behind hears 'false' at its first frame's callback from the display server, so once it has been shown; one that opens in front hears 'true' before that.
  - The backend's rule is in one new file, activation.rs. A new part, active-look, checks both openings and the menu whose keyboard is taken, on sway and under our compositor.
  - To do: compile, see the check fail without the patch, time the part.
