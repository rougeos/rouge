---
id: T1756
title: Desktop: a menu opened by a key has its first item chosen
status: done
owner: t1756-key-menus
area: kit
created: 2026-12-26
updated: 2026-12-27T01:22Z
parent: T1599
---

## Goal

In the Control Center, with the keyboard on the arrow of the Accessibility tile, Space opens the menu, but no item is chosen in it. Return does nothing, and the down arrow goes to the next tile.

This task began with another reason: that a menu out of the bar or the Control Center could take the keyboard after a press of the pointer only. A trial showed that this is wrong. Space opens the menu, the arrows, Return and Escape work in it, and the focus goes back to where it was.

What was settled on 2026-12-26, by our rule that behavior follows macOS (D63):

- Space opens a menu, and its first item is chosen then.
- Return stays with the window's default button, as for every other button. The page that promised otherwise is corrected.
- The down and up arrows go on moving between the tiles of the Control Center. Elsewhere they open the menu, if that is simple to tell apart.

It matters for whoever uses the keyboard alone, or a screen reader. In the Control Center these menus hold Increase Contrast and Reduce Motion, which are there for just these people.

## Done when

- [x] In the Control Center and in an ordinary window, Space on a menu's button opens the menu with its first item chosen, and Escape closes the menu alone; Return in a dialog still presses the default button
- [ ] The same holds for a menu of the menu bar, once the bar can be reached from the keyboard
- [x] An app cannot take the keyboard this way without a key that the person pressed in it; seen red once

## Log

- 2026-12-26T19:31Z assigned: t1756-key-menus
- 2026-12-26T19:31Z Given to an agent. First it finds out where the key is refused: the compositor's rule and the renderer both take a key for this already, as far as the code says, so the reason written in the goal is not shown yet.
- 2026-12-26T19:31Z started
- 2026-12-26T19:32Z Branch kit/t1756-key-menus from 69a0f1e13. Reading so far, not yet shown: a key may be refused before any popup is asked for (the renderer presses a button on Space, not Return). Trial on a hosted runner next.
- 2026-12-26T19:46Z Cause, shown by a trial under our compositor (hosted job gh-51998630745), column, keyboard on the Accessibility chevron:
  - Return: no popup is asked for. The renderer presses a button on Space only; Return goes to on_key or the default button, and Menu handles no key.
  - Down arrow: moves to the next tile. Nothing on the trigger claims it.
  - Space: the menu opens and the compositor grants the grab for the key's serial; arrows, Return and Escape work, and the focus is back on the arrow. No item is chosen as it opens.
  - So the written belief that a popup takes the keyboard on a press only is wrong. Told the coordinator; waiting before the repair.
- 2026-12-26T19:47Z reworded item 1 of 'Done when'; it was: In the Control Center, Return, Space or the down arrow on the Accessibility tile's arrow opens its menu, the first item is chosen, and Escape closes the menu alone
- 2026-12-26T19:47Z The coordinator read the cause and settled the keys: Space opens with the first item chosen; Return stays the default button's (D63); the arrows open a menu only where they do not already move the focus. Goal and first item reworded to that.
- 2026-12-26T19:47Z reworded the title; it was: Desktop: a key opens a menu out of the desktop's own surfaces
- 2026-12-26T19:47Z reworded the goal; it was:
  - A menu of the desktop's own surfaces, such as the menu bar or the Control Center, opens by a press only. With the keyboard on the arrow of the Accessibility tile, Return does nothing.
  - The reason: a menu out of such a surface takes the keyboard for itself, and today that is given for a press of the pointer alone (`kit/docs/shell-surfaces.md`, "No key opens a menu of the bar yet").
  - Whoever uses the keyboard alone, or a screen reader, cannot reach what is in these menus. In the Control Center that is Increase Contrast and Reduce Motion, which are there for just these people.
  - Found on 2026-12-26, while the Control Center's checks were written (T1732).
- 2026-12-26T19:49Z Repair as the coordinator ruled, commit c107df74d: a Menu opened by a press that no pointer gesture owns (Space, a screen reader) has its first item that can be chosen. Return and the arrows are unchanged; no compositor or renderer change. Checks running (gh-51999634931).
  - Select, read in the code, not tried: Space opens it with the chosen value highlighted (none when nothing is chosen). Down and Up do not open it: the renderer opens on arrows only for the role combobox, and ours is a button. Inside a focus group they move the group. Not changed.
  - The compositor's rule for the third item has checks already in desktop/compositor/test/headless-check.py: popup_grabs (security 1: no focus, unmapped window, an old serial, made-up serial 0) and key_release (T1484: which key serials give a grab).
- 2026-12-26T20:22Z Checks on a hosted arm64 runner, head 7783f68bb (gh-52001541478): menus and column 71 PASS, 0 FAIL, 0 UNJUDGED; typecheck clean.
  - Faults seen red, each on its line: no first item on Space, a press keeping the first item, Return taken by the trigger, Escape doing nothing (the column's lines for the first and last in gh-51999634931).
  - Left: merge main when the thirty-first is there, then one job on each processor type.
- 2026-12-26T20:22Z Read and accepted by the coordinator; it goes into the next build, whose whole runs judge it on both processor types.
  - Left out on purpose: Down and Up on a menu's button. A button cannot know whether a group around it moves the focus with that key. The renderer knows, and already does it for one kind of field; a small patch there would cover menus and selects alike. It would also have to say which key it was, as Up chooses the last item.
- 2026-12-26T20:22Z The coordinator accepted the branch (head 7783f68bb) into the next build's tree as it is; its whole runs judge it on both processor types. x86_64 was not run by me. Arrow keys stay left out.
- 2026-12-26T21:05Z checked: In the Control Center and in an ordinary window, Space on a menu's button opens the menu with its first item chosen, and Escape closes the menu alone; Return in a dialog still presses the default button
- 2026-12-26T21:05Z checked: An app cannot take the keyboard this way without a key that the person pressed in it; seen red once
- 2026-12-26T21:05Z On main (29a9b5617). A menu opened by Space has its first item chosen, in the Control Center and in every window; read in the whole runs on both processor types. That an app cannot take the keyboard without a key pressed in it is held by the compositor's own checks (popup_grabs, key_release).
- 2026-12-26T21:05Z blocked: Its last item waits until the menu bar can be reached from the keyboard at all.
- 2026-12-27T01:22Z done

## Result

On main (99f243b46, the thirty-second build): Space on a menu's button opens the menu with its first item chosen, and no app can take the keyboard without a key pressed in it.
The menu bar's own menus are the one item left. The bar cannot be reached from the keyboard yet, so that item is part of T1790, which has it in its list.
