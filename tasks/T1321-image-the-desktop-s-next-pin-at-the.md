---
id: T1321
title: Image: the desktop's next pin, at the eighth joint tree
status: in-progress
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T07:47Z
parent: T704
---

## Goal

The image runs the desktop at Kit's eighth joint tree, 6dd6c9db3.

It brings the launcher's repair for installed apps (T1284), a player's picture from its own folders (T1277), the portal's answer for apps that keep the screen on (T1119), the look of GTK apps, off for now (T761), and the font name that sandboxed apps are told (T1292).

## Done when

- [ ] All refs of the desktop and of the framework's packages, and the portal's own, name the same commit; from now on they move together
- [ ] An installed Flatpak app is opened from the launcher in an image test, in a session started as a real computer starts it (T1284, T1188)
- [ ] The program for the look of GTK apps and its unit are in the image, off; a test shows that nothing of it runs or is written while it is off, and what it writes when it is on
- [ ] A sandboxed app that asks for the interface font by the name it is told gets our font (T1292)
- [ ] G14 has no exception for a picture in the player's own folders any more (T1277)
- [ ] Our four units that were excepted from the list of refused system calls are no longer excepted (T1228)
- [ ] A full run is read by the coordinator; first frame, memory and image size are given beside main's

## Log

- 2026-12-24T07:46Z started
- 2026-12-24T07:47Z The portal's new answer for apps that keep the screen on (T1119) had both outside readings before it landed, and a second one after the repairs, says the kit coordinator; checked that main has the file that was read, plus one small repair.
