---
id: T569
title: Framework: a kept app closed before its first content does not reopen
status: in-progress
owner: app-launch agent
area: kit
created: 2026-12-22
updated: 2026-12-22T19:09Z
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
