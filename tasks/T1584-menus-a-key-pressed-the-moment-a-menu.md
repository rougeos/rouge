---
id: T1584
title: Menus: a key pressed the moment a menu shows is lost now and then
status: in-progress
owner: t1584-lost-key
area: kit
created: 2026-12-26
updated: 2026-12-26T08:36Z
parent: T444
---

## Goal

An open menu answers every key from the moment it can be seen.

Seen once, in the framework's run 51906760403 (arm64, shard 6), in the check `blur.scale-1.dark.hidden-bar.leaving-at-once`: a menu was opened by a click, its first picture was on the screen, Escape was sent, and three seconds later the menu was still open. The compositor made no leaving picture, so the menu's popup never went. The next check's red line follows from it.

The same check has passed in all its other runs (over a hundred), with the menu gone within a tenth of a second. The branch it was seen on changes nothing about menus.

For a person it is an Escape, an arrow or a Return that does nothing when it follows the opening at once, as somebody quick at the keyboard types.

## Done when

- [ ] The way the key is lost is brought about on purpose and named from a trace, not from the code alone.
- [ ] A key pressed at any moment after a menu's first picture reaches the menu: Escape, the arrows, Return and a letter, for a menu, a select and a context menu, in the window and in a surface of its own.
- [ ] A check that is red without the repair holds it, in a behaviour part.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-26T06:32Z assigned: t1584-lost-key
- 2026-12-26T06:32Z started
- 2026-12-26T06:35Z Read the check, the menu list, popups.rs and the pinned renderer's popup host. Plan sent to kit-coordinator; waiting before writing code.
- 2026-12-26T06:37Z Trial written (kit/packages/components/test/trial_lost_key.py, trial only); smoke job gh-51910196339.
- 2026-12-26T06:44Z Trial works (smoke gh-51910375569): 13 of 24 keys sent before the first picture were not acted on by a menu in its own surface (compositor had the keyboard on the window at send); 0 of about 180 sent after it. Six 30-minute series started.
- 2026-12-26T07:14Z reworded the goal; it was:
  - An open menu answers every key from the moment it can be seen.
  - Seen once, in the framework's run 51906760403 (arm64, shard 6), in the check \`blur.scale-1.dark.hidden-bar.leaving-at-once\`: a menu was opened by a click, its first picture was on the screen, Escape was sent, and three seconds later the menu was still open. The compositor made no leaving picture, so the menu's popup never went. The next check's red line follows from it.
  - The same check has passed in all its other runs (over a hundred), with the menu gone within a tenth of a second. The branch it was seen on changes nothing about menus.
  - For a person it is an Escape, an arrow or a Return that does nothing when it follows the opening at once, as somebody quick at the keyboard types.
- 2026-12-26T07:16Z Lost keys reproduced (six 30-min series, menu in its own surface). Before first picture: about 55% not acted on (keyboard still on the window). After it, scene that failed (material off/on, loaded): lost mostly at gap 0, with the compositor's keyboard on the popup; 0 at 10-60 ms. Plain scene: some lost at every gap, many with the keyboard on the window though the menu shows. Traced series running: gh-51914295822, gh-51914301111.
- 2026-12-26T07:27Z Cause of the after-picture loss, from traces: popups::parent_focus drains the popups' queued input without the window's state lent, so the key is dropped; when the key is read inside that call the app aborts (30 of 30 'deaf' rounds). Repair written (lend the state there), in trial: gh-51915522380; backtrace run gh-51915511403.
- 2026-12-26T07:33Z Calls of the popup host that can run queued input or a frame:
  - poll_events and drain_actions (popups::poll): lent already.
  - handle_parent_focus_changed (popups::parent_focus): not lent, repaired.
  - set_content, set_interactive_builder: install only; the frame runs at the next poll (lent).
  - set_scale_factor, reposition, dismiss, handle_parent_closed: no input is read or queued input run.
  - press_element, focus_element (inspect's act): run at the next poll (lent).
  - open_fitted: runs a new content's first frame with no state lent and no input. A focus-change handler on an autofocused field there could abort the app the same way; not tried yet.
  - Who meets it today: only menus in a surface of their own. Checked in the source: off by default for windows (KIT_OVERLAY_SURFACES, set nowhere under os/); always on in a shell surface, but the desktop's own apps (kit/apps/shell*) use no Menu, ContextMenu, Select, Popover, MenuList or overlay prop.
- 2026-12-26T08:05Z Trials with the repair (kit run 51916015335, success): no abort or deaf menu; single lost key just after the first picture unchanged (gap 0: 613/5084 in the failing scene), so its cause is still open. In-window menus: 0 lost of 17,484. Tracing the popup host: gh-51919432025.
- 2026-12-26T08:19Z Instrumented trace read (gh-51919432025, lost rounds at gap 0): the key reaches the popup's runtime, the popup is open, mapped and has content, but that runtime has no focus and no modal at that moment, though the picture is up. Second key (3 s later) finds both and works. Why the modal is not there yet: not known; traced further in gh-51920875530 (modal events, steps).
- 2026-12-26T08:36Z Cause traced (gh-51921688340, popup host and runtime patched only in the job). The popup runtime's first two commits have modal scope None (after layout_now, then the first prepare that makes the picture); the third commit opens the modal and gives the menu focus. A key read between the picture and that commit reaches a runtime with focus None and is dropped. Passing rounds have the third commit before the key. Why the modal is left out of the first commits: tracing in gh-51922710065.
