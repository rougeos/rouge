---
id: T1094
title: Commands: Copy, Paste, Undo and Select All from a menu reach the text field with the focus
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-24T02:35Z
---

## Goal

A menu's Copy, Paste, Undo and Select All work in the text field that has the focus.

Today their keys do, and the menu's items do not: the item is drawn disabled while a field has the focus, although Command-C works. `kit/docs/commands.md`, "Left out", names what is missing: a request to the core that asks the focused field to do it.

Found while T741 was designed: a list of shortcuts and the launcher run commands from outside the window, as a menu does, so they would show Copy as not available too. The kit coordinator, 2026-12-23: it matters on its own, as a menu's Copy in our apps is wrong today.

It comes after T741's design round.

## Done when

- [ ] Cut, Copy, Paste, Undo, Redo and Select All picked from a menu do in the focused text field what their keys do there
- [ ] Such an item is enabled exactly when the field can do it, and disabled when no field has the focus and nothing in the app handles it
- [ ] An app's own Copy (a list, a table) goes on working when no field has the focus
- [ ] Checked by behavior on Linux and macOS, each check seen to fail first; kit/docs/commands.md and kit/docs/changes.md say it

## Log

- 2026-12-23T23:13Z started: reading first: how a menu's Copy, Paste, Undo and Select All could reach the field that has the focus
- 2026-12-23T23:30Z The way chosen, written in the core, the backend and the TypeScript packages; not compiled yet.
  - The backend tells the app which text field has the focus and which edits it can do now (a new event, `edits`, sent only when that changes). The app has one done with a new operation, `ed`: the field does what the key does.
  - A menu takes the focus while it is open. The field it opened over stays the one the edits go to, and has the focus again when the menu closes. A press on what opens a menu no longer takes the focus from the field.
  - In the registry, the field with the focus goes before every handler for the menu bar, as it does for the keys. In a menu inside the interface the part the menu is in comes first, then the field, then the window. A command button is left as it was: a press on it takes the focus.
  - No patch of the renderer.
  - TypeScript: types clean, the tests of the two packages pass, and each new one was seen to fail with its rule broken (9 breaks).
  - Found on the way, from the source: with nothing selected, a field keeps the Copy key and does nothing. The page says it goes on to the window's Copy. I check it by a key, then correct the page.
- 2026-12-23T23:42Z The first compile (hosted job gh-51464197144) is clean: the core's tests and the backend's own pass, with and without the default features. The interface list is written again by it.
  - All 1,398 TypeScript tests of the workspace pass.
  - The behavior check is written as one script for Linux and macOS: a new part, edit-menu, with fifteen checks, twice on Linux (menus drawn in the window, and in surfaces of their own), and a step in the macOS job.
  - Found and repaired while writing it: an Undo from the menu in a long text scrolled away from its caret changed text out of sight. The key brings the caret into view, and now the menu does too.
  - Its first run, with fourteen breaks that must each be caught, is hosted job gh-51465999605.
- 2026-12-24T00:05Z The first behavior run (gh-51465999605), with real presses and keys on arm64: the main path works.
  - Passed with menus drawn in the window: nothing focused, after typing, Undo and Redo, Escape, Copy and Paste between two fields, Cut.
  - It then stopped on a fault of the check itself (a menu bar's titles are not in the tree under an open menu). So the submenu, the button's menu, the context menu, the secure field, the list, the moved focus and the long text have not run yet, nor any menu in a surface of its own.
  - The neighbors' parts are green: menus, commands, field-caret, initial-selection, menu-ring, focus-at-start. Those that need our compositor were not judged there.
  - Changed since: a field is scrolled to its caret once the edit is drawn, whatever menu asked for it. The first way counted on the focus coming back, which it does not do for menus in a surface of their own, nor for the system's menus on a Mac.
  - Eight of the fourteen breaks were not pinned to the check that must see them; they are now, and there are eighteen. Second run: gh-51469634143.
- 2026-12-24T00:05Z Correction of the entry before this one, on the breaks: of the fourteen, four were caught by the check named and ten were not.
  - Six of the ten could not be seen, since the check had stopped before it came to them. Four were seen by an earlier check than the one named.
  - The second run has 19, each pinned to the check that comes to it first.
- 2026-12-24T00:06Z The coordinator set the order (their message of 00:06Z): T820's several windows land first, on kit/t820-on-f.
  - This branch finishes its run on the base it has, then merges that head once, and the full run is asked for on the merged head.
  - A case is added with the merge: with two windows open, the Edit menu's items are those of the window in front, and an edit goes to its field and never to the other window's.
- 2026-12-24T00:31Z Second behaviour job (f9c1ba6), ended with failures, read by me.
  - The module builds; the core's tests and the menus, commands and field-caret parts are green.
  - edit-menu, menus inside the window: no-field, typed, undo-redo, escape, copy-paste, cut and another-title pass; submenu fails (after the press on the row that opens the submenu the field's edits are lost, so Select All does nothing and the menu stays).
  - edit-menu, menus in surfaces of their own: stops at the first case, Escape does not close the menu there.
  - Breaks: 11 of 19 caught by the check named; 7 were not reached because the submenu case stops the run, 1 was hidden behind another check's wrong want.
  - Next: the submenu, the secure field's want, the surface half, then one more job.
- 2026-12-24T00:35Z 368a7c67e, third behaviour job started (gh-51474394530, about 35 minutes).
  - The submenu: a press on a row of a submenu took the focus from the menu to nothing, so the field's edits were gone before the row ran. A press inside a menu now leaves the focus where it is.
  - The secure field: it keeps no step to undo (read in the renderer), so the check's want was wrong; the check and commands.md now say it.
  - Menus in surfaces of their own: what opens a menu no longer takes the focus on a press, so with nothing focused it had none after the menu either; it takes it now as the menu opens. The check sends Escape from the session's own keyboard; the job prints why a new virtual keyboard's Escape was lost on sway.
  - Two more breaks (21): the press in a submenu, and that trigger's focus.
- 2026-12-24T00:36Z Read against several windows (T820): an element's key is its test id, so two windows of the same kind have elements with the same key, and the field with the focus could be taken for the other window's. The lookup is now among the nodes of its own window (find_here); it goes with the next commit, and the two-window case will give both windows the same ids. Four other places in T820's tree look keys up the same way; told to its author, by reading only.
- 2026-12-24T00:38Z While the third job runs: the merge with kit/t820-on-f is prepared as two scripts (nine conflicts resolved, then the two-window case: both windows with the same ids, on sway, menus in the window and in surfaces of their own). Tried on a throwaway head at b9a3c246a: types and the registry's and surfaces' 49 tests pass; nothing of it is pushed. T820's author has the same key fault repaired on its later branch (find_key_in); taken at the merge in place of mine if it is in the head named green.
- 2026-12-24T00:57Z T820's several windows are green at b9a3c246a and merged here once, not pushed yet: the third job still runs on the head before it.
  - The merge adds a case to the check: with two windows open, Edit's items are those of the window in front, and an edit goes to its field.
  - Checked on the merge: types, and the 295 plain tests of the react, commands and cli packages.
  - Next: read the third job, push the merge, and ask for the full run on that head.
- 2026-12-24T01:06Z The third job is read (gh-51474394530, on 368a7c67e, arm64, no compositor of ours there).
  - All 15 cases with menus drawn in the window pass, as do the core's tests and the menus, commands and field-caret parts.
  - 20 of 21 breaks are proved caught. The one of menus in surfaces is not: its check was red before the break.
  - With menus in surfaces of their own on sway, an Escape sometimes does not close the menu, so that half stopped at its first case. The cause is not known.
  - Menus have such surfaces only on our compositor, so that half of the check runs there now, with its test input, as the several-windows check does.
  - Merged: the seventh tree at 9afc139f0, as the coordinator asked. Head 1e4d9ad0c, pushed; types clean; 459 of 462 plain tests pass, and the 3 red ones are the tree's own (told to the coordinator).
  - Started: hosted job gh-51479258351, with our compositor, eleven parts and five breaks.
- 2026-12-24T01:14Z The fourth job stopped at the first compile, on the seventh tree's own error (popup_exit.rs), not on this change; nothing else ran.
  - The tree has repaired it since, with the two files behind the 3 red plain tests. Merged at 2b8fae0a8: head bbc862eb8, pushed, types clean, all 462 plain tests pass.
  - The same job is started again on that head.
- 2026-12-24T01:42Z The job on bbc862eb8 with our compositor (gh-51480484349): 300 checks pass, three fail, all with menus in surfaces of their own.
  - In the window all 16 pass, two windows included. In a surface `typed`, `undo-redo` and `windows` fail: Edit's items were disabled over a field with text.
  - The cause is in the feature, not in the check. What opens a menu takes the focus only when nothing has it, and that was asked in a callback that the renderer always tells of no focus. So every menu in a surface took the focus from the field.
  - Repaired in 6e7b9bd44: it is asked one step earlier, where the renderer does tell. `typed` now says what was typed, and a press waits for the element pressed to have the focus.
  - The backend's unit tests did not compile there (the joint tree's fault, repaired in b0a37d6cf, now merged as 01b6e0d73).
  - On 01b6e0d73: types clean, 465 of 465 plain tests. A hosted job is started on it, with the fault put back as one of its breaks.
- 2026-12-24T02:12Z The hosted job on 01b6e0d73 is green (gh-51484854097, arm64, 28 minutes, our compositor included).
  - 315 checks pass, none fails and none is unjudged, in the eleven parts that a menu, a field or a window is in.
  - `edit-menu` passes all 32: the 16 with menus in the window and the same 16 with menus in surfaces of their own.
  - The core's tests pass, and the backend's 57 unit tests, which did not compile in the job before.
  - All six breaks are caught by the check named, the fault of the job before among them, and the one that was not proved for surfaces until now.
  - Not seen yet: macOS, and x86_64. Both are in the full run, which I ask the coordinator for on this head.
- 2026-12-24T02:14Z The joint tree had moved by 28 commits, with several windows' later steps among them (T820), so it is merged once more before the full run: head b2ea3b42f, pushed.
  - Five files conflicted; both sides are kept in each. The element with the focus is now looked for with the tree's own `find_key_in`, as T820's agent asked, and my own lookup is gone.
  - Types clean, 469 of 469 plain tests.
  - A hosted job is started on it (gh-51489544920): the unit tests, the same eleven parts, and the one break of the line that changed. The other five breaks were proved on code that this merge did not touch.
  - If it is green, I ask the coordinator for the full run on this head.
- 2026-12-24T02:29Z The hosted job on b2ea3b42f is green (gh-51489544920, arm64, 14 minutes, our compositor included).
  - 352 checks pass, none fails and none is unjudged, in the same eleven parts; `edit-menu` passes all 32.
  - The core's tests and the backend's 61 unit tests pass. The interface's record, merged by hand, is the one the job writes. The break of the line that changed is caught, in the window and in a surface.
  - The joint tree has not moved since. I ask the coordinator for the full run on this head: macOS and x86_64 are not seen yet.
- 2026-12-24T02:35Z The coordinator's answer: no full run of its own. The seventh tree gets one with this commit in it, on Linux on both architectures.
  - What nobody has seen is the macOS step, so only that is asked for: the run with the macOS jobs is started on b2ea3b42f (`ci macos`).
  - Green, the coordinator takes the head. If the step itself is wrong, it is repaired and run again.
