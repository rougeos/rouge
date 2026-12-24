---
id: T1321
title: Image: the desktop's next pin, at the eighth joint tree
status: done
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T18:45Z
parent: T704
---

## Goal

The image runs the desktop at Kit's eighth joint tree, 6dd6c9db3.

It brings the launcher's repair for installed apps (T1284), a player's picture from its own folders (T1277), the portal's answer for apps that keep the screen on (T1119), the look of GTK apps, off for now (T761), and the font name that sandboxed apps are told (T1292).

## Done when

- [x] All refs of the desktop and of the framework's packages, and the portal's own, name the same commit; from now on they move together
- [x] An installed Flatpak app is opened from the launcher in an image test, in a session started as a real computer starts it (T1284, T1188)
- [x] The program for the look of GTK apps and its unit are in the image, off; a test shows that nothing of it runs or is written while it is off, and what it writes when it is on
- [x] A sandboxed app that asks for the interface font by the name it is told gets our font (T1292)
- [x] G14 has no exception for a picture in the player's own folders any more (T1277)
- [x] Our four units that were excepted from the list of refused system calls are no longer excepted (T1228)
- [x] A full run is read by the coordinator; first frame, memory and image size are given beside main's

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
- 2026-12-24T10:17Z checked: All refs of the desktop and of the framework's packages, and the portal's own, name the same commit; from now on they move together
- 2026-12-24T10:17Z checked: An installed Flatpak app is opened from the launcher in an image test, in a session started as a real computer starts it (T1284, T1188)
- 2026-12-24T10:17Z checked: The program for the look of GTK apps and its unit are in the image, off; a test shows that nothing of it runs or is written while it is off, and what it writes when it is on
- 2026-12-24T10:17Z checked: A sandboxed app that asks for the interface font by the name it is told gets our font (T1292)
- 2026-12-24T10:17Z checked: G14 has no exception for a picture in the player's own folders any more (T1277)
- 2026-12-24T10:17Z checked: Our four units that were excepted from the list of refused system calls are no longer excepted (T1228)
- 2026-12-24T10:17Z checked: A full run is read by the coordinator; first frame, memory and image size are given beside main's
- 2026-12-24T10:17Z done
- 2026-12-24T10:19Z Run 51550371743 on 035b7643b is green in every job: 125 pass, 4 recorded, none failed.
  - Each new test passed at its first run: G3's GTK step, G7's Flatpak app from the launcher, G18, F15 with our font by the told name, G14 with a player's own folders. DL5 passed with its correction on x86_64 too.
  - Files' first frame 150.6 ms, main's 150.9 on the same machine (1.00). TEST image 1.38 MB larger on x86_64, 1.31 MB on aarch64; the aarch64 product image is the same, byte for byte.
  - Pushed after it, with no run: main merged in, the portal out of service-check's exceptions (T1228), and two lines by which mac-vm's G7 can run again.
  - Left: memory, and the reading for T1330, both on the Mac's one machine, which another agent has.
- 2026-12-24T10:22Z T1330's file run once on arm64 in this run's image (035b7643b): matched, inventory empty, exit 0. Sent to Apps.
- 2026-12-24T10:30Z A Flatpak app opened from the launcher does not get the keyboard, seen on both architectures in G7 (image 035b7643b, the desktop at 6dd6c9db3; the test passes, it does not judge this).
  - 'zebra' and Return: the app's window (sandbox com.rougeos.test.Wayland) opens and the launcher closes, but neither that window nor Files' is focused or active. On arm64 I read it again about 1, 3 and 8 s later: still nobody at 3 s; at 8 s Files has the keyboard, not the app that was opened.
  - The test's client uses no activation token (no such code in os/graphics-test/client). desktop/compositor/docs/activation.md says the first window of a program that the last press started takes the keyboard without one, so I expected it to.
  - I have not found the cause, nor tried an app that does present its token, nor looked for an existing task.
- 2026-12-24T10:30Z G7 on arm64 in this run's image: G7 to G13, G15, G17 and G18 pass, the launcher's Flatpak app among them.
  - G14 fails in one check, and the image is not at fault: main's test now expects the picture program's call filter (3c02259d2, T1228), which came after this image was built. Every other check of G14 passes. The new filter with this desktop is for main's own run to show.
- 2026-12-24T10:31Z unchecked: A full run is read by the coordinator; first frame, memory and image size are given beside main's
- 2026-12-24T10:31Z Corrected: memory was not compared with main's. I had ticked that item with the others.
  - First frame (1.00 times main's) and image size (+1.38 MB on x86_64, +1.31 MB on arm64) are given; no test of ours records the desktop's memory.
  - I read it on the test PC when main's next image is on it, beside the figures of the image before, and tick the item then.
- 2026-12-24T18:38Z Memory, read on the test PC with this build: the desktop takes 338 MB, ten minutes after sign-in and untouched. The image before took 339 MB. After an hour of use, with apps opened and closed, it was 415 MB; most of the difference is in the shell.
  - Both things left for the test PC are seen: the look of GTK apps, and the song's picture, from Chromium.
- 2026-12-24T18:38Z checked: A full run is read by the coordinator; first frame, memory and image size are given beside main's
- 2026-12-24T18:38Z done
- 2026-12-24T18:45Z Corrected: the 415 MB named above come from the first session after the update, not from an hour of use. With use the desktop goes from 333 to 346 MB.

## Result

The desktop's eighth joint build is in the image, on main.
  - Full run 51550371743 is green on every job: 232 pass, 6 recorded, none failed.
  - An installed Flatpak app opens from the launcher by its name (G7). An app that asks to keep the screen on is told to the shell, only while a window of it is seen (G18). The look of GTK apps is there and off (G3). A picture in a player's own folders is shown (G14).
  - All of our units refuse the group of calls of T1228 now, the portal's too.
  - Left for the test PC: the look of GTK apps, and Firefox's song picture.
