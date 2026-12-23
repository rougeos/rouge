---
id: T1094
title: Commands: Copy, Paste, Undo and Select All from a menu reach the text field with the focus
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T23:42Z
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
