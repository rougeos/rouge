---
id: T2231
title: Apps end while they still have a screen
status: in-progress
owner: t2165-seen-windows
area: kit
created: 2026-12-27
updated: 2026-12-27T22:50Z
parent: T486
---

## Goal

When the computer restarts, the apps of today lose their screen before anybody has told them to end. They stop with an error, and one that saves at its end (another maker's editor with its rescue copy) is too late.

Seen on the test PC on 2026-12-27: at a restart our apps ended with status 1, "Connection reset by peer".

The cause is in how they are started. The end of the session first stops what belongs to the graphical session, with the compositor still there. An app that keeps running without a window says that it belongs to it; an ordinary app does not, neither in its own unit nor when our launcher starts it.

## Done when

- [ ] At a restart, a shutdown and a sign-out every app is told to end while the compositor still answers: ours, a program of the image, and an app from the store
- [ ] The compositor's record of windows is written before the first app ends, so that they all come back
- [ ] A crash of the compositor and its restart do as before; a check seen red without the change
- [ ] Seen on an image: an app that writes something at its end has written it

## Log

- 2026-12-27T22:34Z started
- 2026-12-27T22:37Z The base's half is built and tried on the test PC (image 1.20261227.7154): every unit named app-…, a service or a scope, transient or not, is now part of the desktop's target.
  - Without it a Flatpak app lost its display and ended with an error at the session's end; with it all four apps were asked to end first.
  - It is on the fifteenth joint branch with a check in G3.
- 2026-12-27T22:49Z started
- 2026-12-27T22:49Z Read the three ends against the base's drop-ins (base/joint-15).
  - The login service's word and the account service's Ending freeze the record first; a case for both is written and runs as a hosted job (gh-52183700862).
  - A stop of the session unit alone, and an app's write at SIGTERM, have gaps; both are with the Kit coordinator.
- 2026-12-27T22:50Z The base has built its half (on its next joint branch): every app's unit and scope, however it was started, now ends with the session's target, while the desktop's screen is still there. Tried on the test computer with three of our apps and one Flatpak app.
  - What is left here is small: a check that the record of open windows is written before the first app goes, and an app that is told to end while it still writes to its database waits for that write.
