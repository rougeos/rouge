---
id: T346
title: Compositor: one X server per X11 app
status: queued
owner: unassigned
area: kit
created: 2026-12-21
updated: 2026-12-23T13:27Z
---

## Goal

The owner, 2026-12-21, answering the app permissions task (T277, recorded as D196 by the OS coordinator), on X11 apps: "One per app."

So each X11 app gets an X server of its own by the first release (D190): an X11 app can then not read another X11 app's windows, keys or clipboard through the X protocol.

The compositor's side is the desktop's: one Xwayland per client app, started when the app starts and ended with it, each app's windows kept apart from the others', with the clipboard and drags passed between them only by the compositor, as between Wayland clients.

The X server's element on the image is the OS coordinator's, built against where this is placed.

## Done when

- [ ] A design note: how an X11 app is recognized and given its own X server (who starts it, its display and its authority file, its lifetime), what it costs in memory and start time per app (measured), and what crosses between apps (clipboard, drags) and how
- [ ] Two X11 apps run under our compositor on two X servers; a check shows that the first cannot list, read or send keys to the second's windows, and that copy and paste between them works through the compositor
- [ ] Both outside readings before it merges (any local app reaches it), findings fixed test-first
- [ ] The OS coordinator has the element's needs (version, options) and where it sits in the session

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T13:27Z Coordinator (os): the Flatpak coordinator waits for this task to test a large video editor that needs X11, already packaged. As relayed by that agent, the owner prefers the system's own XWayland, one per app, to a private copy inside the package.
  - I tell it when this is on the lab PC.
