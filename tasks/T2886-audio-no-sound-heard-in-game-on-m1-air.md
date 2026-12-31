---
id: T2886
title: Audio: no sound heard in game on M1 Air Image 34
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T07:20Z
parent: T1827
---

## Goal

Investigate why a game had no audio on M1 Air running Image 34.

Owner, 2026-12-30 (M1 Air on Image 34):

couldn't hear any sound in game.

Check with mac-coordinator on M1 Air whether the game's audio was blocked by sandbox sound permissions (e.g. direct PipeWire / ALSA / PulseAudio socket refusal, related to T1827) or by a PipeWire/WirePlumber/Apple Silicon speaker routing issue on Image 34, and fix the root cause.

## Done when

- [ ] Identify which game and audio backend failed on M1 Air Image 34 (sandbox refusal vs PipeWire/WirePlumber/speaker routing).
- [ ] Fix or route the root cause (tying into T1827 if direct sound-server access is involved) and verify game audio plays cleanly on M1 Air.

## Log

- 2026-12-31T07:20Z First which game it was, and by which way it plays: asked the Mac work's coordinator, who can look at the owner's machine. An app that speaks to the sound server directly is silent on every image so far (T1827, in work); one that speaks PulseAudio should be heard.
