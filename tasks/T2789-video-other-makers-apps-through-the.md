---
id: T2789
title: Video: other makers' apps through the system's closed-in decoder, as a plug-in
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T11:51Z
parent: T2628
---

## Goal

Apps from other makers decode H.264 and H.265 today with the FFmpeg that comes with their shared base package, inside their own process. The system has a decoder that runs closed in by itself (D479), used only by apps built on our framework.

A plug-in for GStreamer could hand the video of other apps to it, so that a damaged or hostile file meets a process that reaches nothing.

The owner, 2026-12-30, on T2676: "is there any way we can also 'offer' x264 decoding to 3rd party apps? Just like macOS/Windows do?" Nothing fails to play without this; it is more safety. It waits until the M1 is ready as a main computer.

## Done when

- [ ] It is known which of the apps people install most play video through GStreamer, and whether they take a decoder from a plug-in without a change
- [ ] A trial shows one such app playing H.264 through the system's decoder, with its cost at 1080p and 4K
- [ ] The owner has the result and a recommendation

## Log

- 2026-12-30T11:51Z A second way, from the lead coordinator: the helper also answers in VA-API, for players that do not use GStreamer. To be tried beside the plug-in; whether players accept a decoder without a graphics card behind it is not known.
