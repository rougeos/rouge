---
id: T1321
title: Image: the desktop's next pin, at the eighth joint tree
status: in-progress
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T08:57Z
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
- 2026-12-24T08:15Z All refs and the portal's own are at 6dd6c9db3, and own-elements refuses two commits among them (12 elements).
  - The tests are written, not run yet: GTK style off and on (G3), a Flatpak app from the launcher (G7), a sandboxed app that keeps the screen on (new id G18), the font by the told name (F15), and no exception for a player's own folders (G14).
  - The licence steps of the four crate elements pass at the new pin. The portal element was built by itself for arm64, its unit tests included.
  - Next: these tests in the arm64 machine on the Mac, after T1313's trial and Apps' run.
- 2026-12-24T08:16Z To take along: the line for DESKTOP_STARTUP_ID in rouge-dev-app (T1296, GTK 3's older name). It does nothing until a pin has Kit's side, so it can go in with this one.
- 2026-12-24T08:17Z For G8, from the apps coordinator (T1326): one Open over the bus with a folder in Home and /usr together, while a window is open. Expected: NotInHome, and the same window, folder and selection; then a valid single folder as the control.
- 2026-12-24T08:35Z Waiting for the Mac's build lock, all three slots taken by others at 08:35 UTC, with Apps' run (T1312) ahead of mine.
  - Main is merged in (T516 and T783 with it), the quick checks pass again. The tests of this pin run in the VM after Apps' run.
- 2026-12-24T08:36Z service-check's exception for rouge-portal.service (os/tools/service-check, NOT_HELD) is this task's to take out, with the pin that carries the unit's new line.
- 2026-12-24T08:57Z Pushed as 035b7643b on base/desktop-pin7, main merged in; the full run is 51550371743.
  - The new tests were not tried before the push, on the coordinator's word: the Mac's one machine was another agent's. They are tried there while the run builds, if it comes free.
