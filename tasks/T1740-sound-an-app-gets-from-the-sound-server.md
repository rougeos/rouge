---
id: T1740
title: Sound: an app gets from the sound server what it needs to play and record
status: in-progress
owner: t1717-sound
area: os
created: 2026-12-26
updated: 2026-12-26T17:41Z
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
