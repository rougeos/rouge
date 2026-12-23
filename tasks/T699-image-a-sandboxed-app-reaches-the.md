---
id: T699
title: Image: a sandboxed app reaches the compositor only through its own context
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T09:10Z
---

## Goal

In the image, an app reaches the compositor through its sandbox's context, and in no other way.

The desktop's design is desktop/compositor/docs/proposals/security-context.md (T609). With it the compositor knows which app is asking, by a fact the app cannot change, and shows each app only what the owner has ruled it may use.

Flatpak 1.18.6 uses the protocol by itself: read in its source on 2026-12-23. If the compositor does not offer it, Flatpak hands the app the ordinary socket and says so only in its debug log. If the set-up fails, the app gets no display.

Starts when the protocol is on main and in a pin of the desktop's elements.

## Done when

- [ ] In the image, flatpak run and the portal's sub-sandbox each give the compositor a client with the app's id
- [ ] The ceiling refuses the socket inherit-wayland-socket, in its own file and in a grant
- [ ] No file permission the ceiling allows reaches the ordinary socket or the compositor's control socket (T686 refuses all of xdg-run)
- [ ] What an app is offered equals the desktop's table (T611)
- [ ] An image whose compositor does not offer the protocol fails the image test, since Flatpak would fall back in silence
- [ ] A dev container given the display gets a context of its own, under a name agreed with the desktop (spec 05)
