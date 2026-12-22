---
id: T569
title: Framework: a kept app closed before its first content does not reopen
status: in-progress
owner: app-launch agent
area: kit
created: 2026-12-22
updated: 2026-12-22T19:14Z
---

## Goal

A kept app whose first window is closed before its content has appeared does not open a window when it is started again.

Found by the apps side on Files (their T562), 2026-12-22, five times of five under our compositor run headless: Files is started by its desktop entry, its first surface is closed before any content is drawn, and 350 ms later the same entry is started again. The process is still there and still owns its bus name, a window key is left in its database, and no window appears. Closing after the content has appeared works.

Their guess, not confirmed: the window's close reaches the reconciler before the window has been claimed.

## Done when

- [ ] The cause is named from a trace, not from the guess
- [ ] A check in the lifetime part closes the first surface before the first content and starts the app again: a window appears; it fails on main as it is today
- [ ] The fix, with the kept window state consistent after such a close

## Log

- 2026-12-22T19:09Z Given to the app-launch agent, ahead of T558's code: the cause from a trace, the failing check, then the fix.
- 2026-12-22T19:14Z started
- 2026-12-22T19:14Z Read the apps side's probe (their worktree, read only): early.py, early.log, early-close.log.
  - The probe closes the window 1 ms after it maps, before any content; 350 ms later it starts the same desktop entry again, which hands the running process an activate.
  - Five times in five: the same process keeps the name, a key stays in the database, and no window appears.
  - Reading kit, the likely path, still to be shown by a trace: the backend sends windowclosed only to a connected app thread (lib.rs, emit, drops an event when no thread has connected); the app thread connects in render().
  - A close before that is lost: the app's first <Window> then counts as open, and an activate does nothing.
  - Branch kit/t569-early-close from main; the check in the lifetime part, with a trace of the window's state, first.
