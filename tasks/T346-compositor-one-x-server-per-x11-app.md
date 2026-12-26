---
id: T346
title: Compositor: one X server per X11 app
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-21
updated: 2026-12-24T02:35Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

The owner, 2026-12-21, answering the app permissions task (T277, recorded as D196 by the OS coordinator), on X11 apps: "One per app."

So each X11 app gets an X server of its own by the first release (D190): an X11 app can then not read another X11 app's windows, keys or clipboard through the X protocol.

The compositor's side is the desktop's: one Xwayland per client app, started when the app starts and ended with it, each app's windows kept apart from the others', with the clipboard and drags passed between them only by the compositor, as between Wayland clients.

The X server's element on the image is the OS coordinator's, built against where this is placed.

## Choice

Older apps installed as apps (Krita, VLC and others) run sandboxed. May the first release open them although a file or a picture cannot be dragged out of them yet?

Your answer settles downloaded programs: they do not run. This is the other half, about the older apps a person installs from the store.

Copy and paste works with every app, and dragging a file into them will work too. Only dragging something out of them does nothing at first. You would save it and open it from Files. It can come in a later version.

I recommend yes: few people would miss it, and waiting for it would hold back all of these apps.

1. Yes, dragging out comes later
2. No, these apps wait until it works

Lean: 1

## Done when

- [x] A design note: how an X11 app is recognized and given its own X server (who starts it, its display and its authority file, its lifetime), what it costs in memory and start time per app (measured), and what crosses between apps (clipboard, drags) and how
- [ ] Two X11 apps run under our compositor on two X servers; a check shows that the first cannot list, read or send keys to the second's windows, and that copy and paste between them works through the compositor
- [ ] Both outside readings before it merges (any local app reaches it), findings fixed test-first
- [ ] The OS coordinator has the element's needs (version, options) and where it sits in the session

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T13:27Z Coordinator (os): the Flatpak coordinator waits for this task to test a large video editor that needs X11, already packaged. As relayed by that agent, the owner prefers the system's own XWayland, one per app, to a private copy inside the package.
  - I tell it when this is on the lab PC.
- 2026-12-23T14:50Z started
- 2026-12-23T14:50Z The design note is being written, on its own branch; no code tonight.
- 2026-12-23T14:52Z assigned: t656-app-package
- 2026-12-23T15:01Z The reading is done and the measuring is queued for the shared slot of the build machines.
  - The two ways compared: the library's X11 window manager inside our compositor, or a small one of its own beside each app's server.
  - At hand and tried tonight: our compositor without a screen, the image's version of the X server (24.1.15) and xwayland-satellite 0.8.3, in a Linux machine without a graphics card.
  - Read so far: the released satellite carries no drag between X11 and Wayland apps; the library does, but only accepts a server it started itself.
  - Both the OS and the Flatpak coordinators have answered.
- 2026-12-23T15:25Z The design note is written and with the coordinator for reading, before it is written up here. No code, nothing landed.
- 2026-12-23T15:30Z checked: A design note: how an X11 app is recognized and given its own X server (who starts it, its display and its authority file, its lifetime), what it costs in memory and start time per app (measured), and what crosses between apps (clipboard, drags) and how
- 2026-12-23T15:30Z The design is read by both coordinators, and the satellite is chosen: a small window manager beside each app's X server, nothing of X11 in the compositor.
  - The note: desktop/compositor/docs/proposals/x11-apps.md on kit/t346-x11-note, 3793c5fe2.
  - Measured without a graphics card: about 13 MB for each further app, 72 ms to a server's first answer. To measure on the image with one.
  - Seen: two apps on two servers do not list each other's windows; copy and paste works, also with a Wayland app.
  - Seen: drags between an X11 app and any other app do nothing yet. That is Kit's next part, and waits for the license answer.
  - Next: the OS side's part (the element, the units, the Flatpak patch), after T527's first stage. One question for the owner is with the coordinator.
- 2026-12-23T15:32Z asked: May the first release open older apps with two limits: nothing can be dragged out of them, and they open only when installed as apps? Some apps still draw their windows the older Linux way (X11). Krita, Audacity, FreeCAD and VLC are among them, as their public packages are made today. On Rouge each of them runs walled off from the others, as you decided. **What works.** They open, look and behave like other windows, and copy and paste works with every app. Dragging a file from Files into one of them is still to be built; I would not release these apps without it. **Limit 1: dragging out.** Dragging a picture or a file out of one of these apps does nothing, also when the other app is an older one. You would save it and open it from Files. This can come in a later version. **Limit 2: downloaded programs.** Krita, Audacity and FreeCAD are also offered on their own sites as a file you download and start directly, outside our app system. A program started that way finds no older-style display, so if it needs one it does not open. The same program installed as an app does. I recommend yes: both limits touch few people, and waiting for the first one would hold back all of these apps. (1: Yes, with both limits; 2: Not without dragging out: these apps wait until it works; 3: Also open downloaded programs that need the older way)
- 2026-12-23T16:45Z OS coordinator: the base's half has its own task, T919: the program's element, the two units and the change to our Flatpak. It starts when T527's first stage is on main.
- 2026-12-24T02:24Z answered: We won't allow any executable to run that isn't sandboxed, so this doesn't apply.
- 2026-12-24T02:25Z The owner's answer (2026-12-24T02:24Z): "We won't allow any executable to run that isn't sandboxed, so this doesn't apply."
  - Read here: limit 2, downloaded programs, falls away. The design already gives such a program no X server, so nothing in it changes.
  - Not answered in words: limit 1, whether the first release may open these apps while nothing can be dragged out of them. It is not taken as a yes; the coordinator decides how to ask.
- 2026-12-24T02:35Z asked: Older apps installed as apps (Krita, VLC and others) run sandboxed. May the first release open them although a file or a picture cannot be dragged out of them yet? Your answer settles downloaded programs: they do not run. This is the other half, about the older apps a person installs from the store. Copy and paste works with every app, and dragging a file into them will work too. Only dragging something out of them does nothing at first. You would save it and open it from Files. It can come in a later version. I recommend yes: few people would miss it, and waiting for it would hold back all of these apps. (1: Yes, dragging out comes later; 2: No, these apps wait until it works)
