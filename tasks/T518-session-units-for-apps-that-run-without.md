---
id: T518
title: Session: units for apps that run without a window (name, start at sign-in, the memory guard's order) (D225)
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-22
updated: 2026-12-29T23:39Z
blocked: Waits for T1622: the same files, and pausing switched on
---

## Goal

Asked by the desktop, from the design the owner accepted on 2026-12-22 (D225, task T486): an app of ours may stay running with no window, and a launch reaches the running app through the freedesktop application interface on the session bus.

What the session needs for it (kit/docs/proposals/app-lifetime.md, section 8, "The session"):

- the unit's name for a single-instance app: app-<id>.service with no instance, in spec 32's naming; agree it or give the name;
- Files started at sign-in with no window, after graphical-session.target, and stopped with the session (the owner said yes to it: D225, point 1);
- the memory guard's order: a system app with no window and no work to lose is ended before the pause and the dialog (the owner said yes: D225, point 3).

T512's four checks on the image already passed, so D-Bus activation into app.slice is known to work.

Nothing of the framework's side exists yet; the first step there (the kept process) is being built, the launch second. This task can wait for the launch step, but the unit's name is needed before it.

## Done when

- [x] The unit's name agreed and written into spec 32 or 34
- [x] Windowless system apps' units started at sign-in and stopped with the session; checked on the image
- [ ] The memory guard ends a windowless system app before it pauses anything or asks; checked

## Log

- 2026-12-22T14:26Z Coordinator: the unit's name agreed and written into spec 32, 'Who is asking': app-<appid>.service with no instance, the id escaped as systemd escapes a unit name, and never a launcher's name before the id. The rest waits for the framework's launch step
- 2026-12-22T14:26Z checked: The unit's name agreed and written into spec 32 or 34
- 2026-12-23T02:22Z Coordinator: the session's part is on main with the Files merge and checked by G8 on run 51215608652: started at sign-in by the session's target (our drop-in, kept until the generator writes the ordering itself, kit T574), with no window, in app.slice. Not built here: the memory guard ending a windowless system app first
- 2026-12-23T14:58Z OS coordinator: asked by T858. When the part that ends a windowless system app first is built, it passes over an app that has a line in the login service's list of work under way (T859).
- 2026-12-27T19:12Z checked: Windowless system apps' units started at sign-in and stopped with the session; checked on the image
- 2026-12-27T19:12Z The start at sign-in with no window and the stop with the session are checked on every image by test G8 (Files). Left: the memory guard ends such an app before it pauses anything or asks; it comes with the next piece of the guard (T1622).
- 2026-12-29T19:01Z blocked: Waits for T1622: the same files, and pausing switched on
- 2026-12-29T23:32Z started
- 2026-12-29T23:39Z The guard's side of ending a windowless system app first is written, with unit tests; the desktop's word of which app has no window is a proposal and a stand-in. Image trial running (52638533812).
