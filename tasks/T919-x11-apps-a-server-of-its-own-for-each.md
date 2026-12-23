---
id: T919
title: X11 apps: a server of its own for each, the base's half
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T16:45Z
parent: T346
---

## Goal

The base's half of one X server per X11 app (D196, T346): an app that asks for X11 gets a server of its own when it starts, and that server ends with it.

The compositor stays without any X11 code. The server is a small program between the app and the compositor (xwayland-satellite, MPL-2.0), started by the person's service manager, one for each running app.

What is the desktop's: the windows' look, dragging in, and what the compositor shows of them (T346).

It starts once the ids kept for our own apps are on main (T527), since both change our Flatpak. Until the owner has answered T888, the program ships unpatched.

## Done when

- [ ] The program is an element of the image, pinned, unpatched, with its licence; its size and what it links are written
- [ ] A socket and a service for each app's start, which end with the app's scope, and refuse to start without the compositor's security context
- [ ] Our Flatpak gives an app that may use X11 its own server's socket and no other; an app that may not gets none
- [ ] Tested on the image: two X11 apps at once see neither each other's windows nor keys, and a killed app leaves no server behind
- [ ] Memory and start time of one server measured on the lab PC
- [ ] Read by both outside harnesses before it merges
