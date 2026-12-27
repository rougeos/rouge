---
id: T1966
title: Desktop: the thirty-seventh version in the image
status: in-progress
owner: T1894's agent
area: os
created: 2026-12-27
updated: 2026-12-27T05:51Z
parent: T1894
---

## Goal

The image carries the desktop's thirty-seventh version (commit 67e6c0310f on main), which its own checks passed on both processors.

What it brings for a person:
- signing in from the sign-in screen comes to its end on a real image: the desktop now says when its first picture is on the screen
- buttons show a short click, one spinner everywhere, a tile that keeps the computer awake

What it brings for the base:
- the receiver for apps' notifications, in the image but not yet switched on (T1832)
- Files' texts in other languages

The thirty-sixth version is skipped.

## Done when

- [ ] The image is built from the thirty-seventh version, with the lines its coordinator named
- [ ] On an image a person signs in at the sign-in screen, and the computer ends the sign-in on the desktop's own word, not on one that the test plays (T1934)
- [ ] The sign-in screen's own keyboard is seen on an image (T1776's last item)
- [ ] Nothing changes for an app's notifications yet: the portal still names no backend for them
- [ ] A full run is green

## Log

- 2026-12-27T05:42Z started
- 2026-12-27T05:44Z Read the desktop's diff bdbc2b254..67e6c0310 and Kit's notes. New: a second portal program with its socket and bus file, app.locales, 'awake = yes' in the shell's piece. kit/Cargo.lock moved (renderer), so node-host's digest changes. The sign-in screen still has no password field (its check never answers it).
- 2026-12-27T05:46Z 12 pins, Kit's element lines, the service check's second name and G26's word are written; fetching the four vendored sources.
- 2026-12-27T05:47Z The pin is being prepared on a branch on top of the ninth joint branch, with the lines the desktop's coordinator named.
  - The program that receives apps' notifications was read by both outside readers for T1832 already; the base's coordinator has read its socket, its bus side and its question to the person's answers, and accepts it.
  - It stays switched off: the portal names no backend for notifications yet.
- 2026-12-27T05:50Z Committed, not pushed: 7052fd9a2 (pin, element lines, service check) and 67e1d0967 (G26 on the desktop's own word). Local checks pass (test_computer in rouge-base). Against the ninth joint branch no freedesktop-sdk key moves. The sign-in screen's keyboard layout (T1776 item 2) cannot be shown yet: that screen has no password field. Waiting for the word to push.
- 2026-12-27T05:51Z Coordinator accepted the commits. Every bundle now installs its translations (f2aa5d57a). Pushing with [image] [lint] [integrity:play,setup]: G26 is in the group 'setup', not in 'play'.
