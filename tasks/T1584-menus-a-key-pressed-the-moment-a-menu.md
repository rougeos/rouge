---
id: T1584
title: Menus: a key pressed the moment a menu shows is lost now and then
status: in-progress
owner: t1584-lost-key
area: kit
created: 2026-12-26
updated: 2026-12-26T07:16Z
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
