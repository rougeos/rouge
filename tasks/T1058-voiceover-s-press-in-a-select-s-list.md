---
id: T1058
title: VoiceOver's press in a select's list chooses the row it just said
status: done
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
parent: T535
---

## Goal

On macOS, in a select's list that we draw, VoiceOver's own press (Control-Option-Space) can choose the wrong row.

It chooses the value that was chosen as the list opened, not the row VoiceOver just said. Return chooses the right one.

Counted on the macOS test VM: wrong 9 of 9 times in a panel, 4 of 7 inside the window. What tells the window's right presses from the wrong ones is not known.

It is older than the menus in panels. A list that is the Mac's own is not touched by it.

**The cause**, tried apart with a small panel that records what reaches a row:

- Our list has a group between it and its rows. VoiceOver then presses the list's selected row, not the one it said.
- With the rows directly in the list the press is right. But VoiceOver then also selects each row the arrows come to, and the renderer answers that with a click, which chooses the row and closes the list.

**What it needs:**

- The renderer: a row whose click chooses a value and closes the list must not offer to be selected. It is `can_be_selected_via_click` in `rune-a11y`, on macOS.
- Our menu list: the group goes, once the renderer has that.

**Two smaller items, not now** (coordinator, 2026-12-23):

- After a menu in a panel closes, VoiceOver says the window's name after the button's.
- In a panel, VoiceOver's hint calls a select's row a "text element". Inside the window it says "list".

## Done when

- [x] With VoiceOver on, its press chooses the row it just said, in a select's list in a panel and inside the window, after each number of arrow presses and at a second opening.
- [x] The arrows only move through the list: nothing is chosen and the list stays open until a press.
- [x] An ordinary list, a sidebar and a table are read and selected with VoiceOver as before.
- [x] The Linux reader checks and the parts that open a list pass.

## Log

- 2026-12-23T21:29Z started
- 2026-12-23T21:32Z A way that needs no patch of the renderer, tried on the macOS test VM in an already built app: on macOS a select's list is told as a menu, and its rows as menu items with a check. The Mac's own select is told that way too.
  - VoiceOver's press then chose the row it had just said 6 of 6 times, in a panel and inside the window, after one and two arrow presses and at later openings. The arrows only moved. Its hint says menu item instead of text element, so that smaller item goes too.
  - Next: this in our backend, on macOS only. The group around a list's rows goes on every platform, as it is not needed any more.
- 2026-12-23T21:35Z On kit/t1058-select-press, bde1733ce, from the fifth tree. No patch of the renderer is needed.
  - On macOS a select's list drawn by us is told as a menu, its chosen option as the item with the check. The rule is one function of the core with a unit test. On Linux it stays a list box.
  - The rows sit in the list itself on every system: the group between is gone.
  - New checks: os.*.reader.select on Linux (options held by the list box, Down only moves, a press from the bus chooses) and os.*.select on macOS (what the list is told as, and a row chosen).
  - Running: hosted job gh-51443569896, which also puts the group back and has to fail then, and a macOS run of my trial branch, whose build goes to the test VM to be heard.
- 2026-12-23T21:38Z The first Linux job stopped at a compile error of mine in the core (gh-51443569896). Repaired in 5ff0dfa70, job gh-51444125813 is running.
  - The macOS run 51443616788 has the same error and will fail. I start it again once it has ended.
- 2026-12-23T21:41Z The macOS run 51443616788 failed at the same compile error, as expected. A new run is started on the trial branch at 680fcd534, with the repair.
- 2026-12-23T21:58Z Heard on the macOS test VM with the build of the macOS run: VoiceOver's press chose the row it had just said 10 of 10 times, seven in a panel and three inside the window.
  - The arrows only moved, and each opening said the chosen row. The menus and the submenu are heard as before.
  - macOS run 51444650072: 0 FAIL, 1 KNOWN (T621). os.surface.select and os.window.select pass.
  - Hosted job gh-51444125813: the core's tests pass; the parts with menus and lists elsewhere 234 PASS, 0 FAIL, 1 KNOWN (T577).
  - In the part with the reader 62 PASS and 1 FAIL, a fault of the new check: inside the window it read a text that is not in the tree while a list is open. Repaired; it now asks whether the list is still open.
  - With the group put back, the new check fails on both paths, as it should.
  - Not heard: an ordinary list with VoiceOver. The unit test holds that it is told as before.
- 2026-12-23T21:59Z checked: With VoiceOver on, its press chooses the row it just said, in a select's list in a panel and inside the window, after each number of arrow presses and at a second opening.
- 2026-12-23T21:59Z checked: The arrows only move through the list: nothing is chosen and the list stays open until a press.
- 2026-12-23T21:59Z My folder and session on the macOS test VM are removed, 180 MB; nothing of mine runs there. Hosted job gh-51447906008 runs the repaired check on acd6f9c96.
- 2026-12-23T22:10Z checked: The Linux reader checks and the parts that open a list pass.
- 2026-12-23T22:10Z The Linux checks pass on acd6f9c96, hosted job gh-51447906008: 63 PASS, 0 FAIL in the part with the reader. With the group put back the new check fails on both paths.
  - The joint tree is merged into the branch, with one conflict in the list of changes; both notes are kept. The merged head itself was not built.
  - Handed to the coordinator. One item stays open: an ordinary list, a sidebar and a table were not heard with VoiceOver.
- 2026-12-23T22:11Z Read and accepted at 1c6c2ea50, in the fifth tree. Left: an ordinary list, a sidebar and a table heard once with VoiceOver.
- 2026-12-23T22:12Z Accepted and in the fifth tree. One more job from the coordinator, on the macOS test VM with VoiceOver: an ordinary list, a sidebar and a table, each compared with the build from before the change; and T996, typing in a password field.
- 2026-12-23T22:27Z checked: An ordinary list, a sidebar and a table are read and selected with VoiceOver as before.
- 2026-12-23T22:27Z Heard on the macOS test VM: an ordinary list, a table and a sidebar (accent look), in the build with the change and in the one from before it. Every step gave the same selection and the same words in both, so the change touches none of them.
  - With VoiceOver's own cursor inside, its press takes the row just said in the list (2 of 2) and in the sidebar (2 of 2).
  - Faults that are older than this change, found on the way:
  - The plain arrows move the selection, but VoiceOver says no row, in all three. In the Mac's own table, tried beside it, it says each row.
  - In the table its press on a cell does nothing (2 of 2).
  - In the sidebar it says image and not the row's name.
  - In the list a group, said as scroll area, stands between the list and its rows, so a person has to go in twice.
  - Read in the renderer and not tried: a change of selection is told on macOS only for roles that count as items, and a table's row is not one of them.
- 2026-12-23T22:44Z done

## Result

On main in b8832447c, heard with VoiceOver on macOS; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
