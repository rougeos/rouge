---
id: T1740
title: Sound: an app gets from the sound server what it needs to play and record
status: done
owner: t1717-sound
area: os
created: 2026-12-26
updated: 2026-12-26T23:01Z
parent: T277
---

## Goal

What an app may ask of the sound server is what it needs to play and to record, and nothing more.

Every app may play sound (D190). It does so through the sound server, which has more functions than that. This piece settles in our own setting files which of them stay, and an image test holds every build to it.

A small piece, before the microphone's own switch (T1733).

## Done when

- [x] The setting is in the image, and a test shows that playing and recording work as before
- [x] A test holds the image to it
- [x] Three apps from Flathub that play or record are tried with it

## Log

- 2026-12-26T17:41Z started
- 2026-12-26T18:01Z Committed on base/sound-server, not pushed: a setting of ours for the sound server, a Flatpak patch for what the sound permission gives, and test G24.
  - Checked in the Linux machine: the app plays and records with our patched Flatpak and the setting. The image test has not run; no local VM, the Mac had no memory to spare.
  - Three apps to try: Firefox, Tenacity, Mumble.
- 2026-12-26T18:11Z Read and accepted; in the joint branch. Test G24 runs in an image for the first time in run 51987783958.
  - Left after the landing: three real apps on the test PC (a browser, a recorder, a voice chat).
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z checked: The setting is in the image, and a test shows that playing and recording work as before
- 2026-12-26T20:38Z checked: A test holds the image to it
- 2026-12-26T20:38Z On main; a test holds the image to it. Left: three apps from Flathub on the test PC.
- 2026-12-26T22:18Z On main and in the test PC's image. What is left is the trial with three apps from Flathub there; it follows the update trial that runs now.
- 2026-12-26T22:58Z checked: Three apps from Flathub that play or record are tried with it
- 2026-12-26T22:58Z Three apps from Flathub tried on the test PC, each playing into a silent output and recording a tone: a browser (Chromium), a recorder (Tenacity) and a voice chat (Mumble). All three play and record.
  - Mumble needs one choice first. It speaks to the sound server directly where it can, and that way is refused for now (spec 03, section on what an app reaches). It still takes it as its first choice, and is silent until the person picks the usual one in its sound setup.
  - 191 of Flathub's 4,224 apps ask for the direct way, 26 of them for nothing else. That is a piece of its own.
- 2026-12-26T23:01Z done

## Result

An app gets from the sound server what it needs to play and to record. On main, held by test G24, and tried with three apps from Flathub on the test PC.
