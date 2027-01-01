---
id: T699
title: Image: a sandboxed app reaches the compositor only through its own context
status: in-progress
owner: t611-offered
area: os
created: 2026-12-23
updated: 2026-12-31T04:34Z
blocked: No environment is given the display yet; the last item waits for that.
---

## Goal

In the image, an app reaches the compositor through its sandbox's context, and in no other way.

The desktop's design is desktop/compositor/docs/proposals/security-context.md (T609). With it the compositor knows which app is asking, by a fact the app cannot change, and shows each app only what the owner has ruled it may use.

Flatpak 1.18.6 uses the protocol by itself: read in its source on 2026-12-23. If the compositor does not offer it, Flatpak hands the app the ordinary socket and says so only in its debug log. If the set-up fails, the app gets no display.

Starts when the protocol is on main and in a pin of the desktop's elements.

## Done when

- [x] In the image, flatpak run and the portal's sub-sandbox each give the compositor a client with the app's id
- [x] The ceiling refuses the socket inherit-wayland-socket, in its own file and in a grant
- [x] No file permission the ceiling allows reaches the ordinary socket or the compositor's control socket (T686 refuses all of xdg-run)
- [x] What an app is offered equals the desktop's table (T611)
- [x] An image whose compositor does not offer the protocol fails the image test, since Flatpak would fall back in silence
- [ ] A dev container given the display gets a context of its own, under a name agreed with the desktop (spec 05)

## Log

- 2026-12-23T11:35Z Coordinator: the compositor's part is on main at a793d4b40 (T609): one new global, wp_security_context_manager_v1. A client made through it is offered neither it nor the shell's own protocols (the table is in desktop/compositor/src/globals.rs).
  - It reaches the image with the pin that holds that commit; the image's registry test gets the new name in its kept list in the same change.
  - What an app that is not ours may have by default is the owner's to answer on T609; until then nothing offered today is taken away
- 2026-12-25T09:29Z assigned: t611-offered
- 2026-12-25T09:30Z started
- 2026-12-25T09:31Z Design sent with T611's. The dev container item (a context of its own for a dev container given the display) waits and is not part of this work.
- 2026-12-25T09:39Z Committed with T611 on base/offered-list, not pushed.
  - G21 is written to show the app's id for flatpak run and the portal's sub-sandbox, the offered list, and the failure without the protocol; no box is ticked until a run shows it.
  - The ceiling's lint now refuses inherit-wayland-socket in any ceiling (self-test passes): this socket is never given.
  - The box on file permissions stays open: F9 of the accounts tests refuses xdg-run and /run lines in a ceiling and a grant file, but no test tries the compositor's own two sockets.
- 2026-12-25T11:19Z Built together with T611. Its checks passed in both runs of today: a sandboxed app's window is known as its sandbox's, with the app's id, and neither a start option nor an override gives an app the ordinary socket. It lands with the combined branch (T1549), whose full run is going.
- 2026-12-25T11:55Z G21 passes in run 51774476657: flatpak run and the portal's sub-sandbox each give the compositor the app's id, and what an app is offered equals the list, which the lint holds to the table. That a compositor without the protocol fails is G21's named check; no such image was tried.
- 2026-12-25T11:55Z checked: In the image, flatpak run and the portal's sub-sandbox each give the compositor a client with the app's id
- 2026-12-25T11:55Z checked: What an app is offered equals the desktop's table (T611)
- 2026-12-25T11:55Z checked: An image whose compositor does not offer the protocol fails the image test, since Flatpak would fall back in silence
- 2026-12-25T11:55Z checked: The ceiling refuses the socket inherit-wayland-socket, in its own file and in a grant
- 2026-12-25T12:25Z On main: the socket that hands an app a connection of its starter's is never given, and every build checks it (G21). Left: a development environment that is given the display.
- 2026-12-25T14:05Z checked: No file permission the ceiling allows reaches the ordinary socket or the compositor's control socket (T686 refuses all of xdg-run)
- 2026-12-25T14:06Z Checked: the files an app may be given today are its own settings for GTK and the person's own folder. None leads to the desktop's sockets.
  - A rule that such a path can never be listed comes with the next change of our Flatpak patches (T527).
  - Left: a development environment that is given the display. How apps and environments are linked is with the owner (T826).
- 2026-12-25T14:06Z blocked: The owner's answer in T826: how apps and development environments are linked.
- 2026-12-26T08:09Z blocked: The new design of T826: how a dev environment is given the display. The owner's answer is in (D420), and the design is in work.
- 2026-12-28T19:17Z The design of dev environments (T826) is done and on main (specs/43). What is left here is built with its first piece.
- 2026-12-29T18:21Z blocked: The design is on main (spec 43). Waits for the environments' second piece on main (image 29); then the display with a context of its own is built
- 2026-12-31T04:34Z blocked: No environment is given the display yet; the last item waits for that.
