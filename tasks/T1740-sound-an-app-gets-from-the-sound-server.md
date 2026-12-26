---
id: T1740
title: Sound: an app gets from the sound server what it needs to play and record
status: in-progress
owner: t1717-sound
area: os
created: 2026-12-26
updated: 2026-12-26T18:11Z
parent: T277
---

## Goal

What an app may ask of the sound server is what it needs to play and to record, and nothing more.

Every app may play sound (D190). It does so through the sound server, which has more functions than that. This piece settles in our own setting files which of them stay, and an image test holds every build to it.

A small piece, before the microphone's own switch (T1733).

## Done when

- [ ] The setting is in the image, and a test shows that playing and recording work as before
- [ ] A test holds the image to it
- [ ] Three apps from Flathub that play or record are tried with it

## Log

- 2026-12-26T17:41Z started
- 2026-12-26T18:01Z Committed on base/sound-server, not pushed: a setting of ours for the sound server, a Flatpak patch for what the sound permission gives, and test G24.
  - Checked in the Linux machine: the app plays and records with our patched Flatpak and the setting. The image test has not run; no local VM, the Mac had no memory to spare.
  - Three apps to try: Firefox, Tenacity, Mumble.
- 2026-12-26T18:11Z Read and accepted; in the joint branch. Test G24 runs in an image for the first time in run 51987783958.
  - Left after the landing: three real apps on the test PC (a browser, a recorder, a voice chat).
