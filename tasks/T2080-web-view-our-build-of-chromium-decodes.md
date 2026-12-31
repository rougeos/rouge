---
id: T2080
title: Web view: our build of Chromium decodes video in hardware on a Mac
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T13:57Z
parent: T1656
---

## Goal

Owner, 2026-12-27, in T1737's thread: "Ok. Sounds like a good plan. We'll do a custom Chromium build in our flatpak to support this, and try to upstream it." (D445)

Chromium has the code that talks to the kernel's interface of such a decoder. Its builds for Linux leave it out, and its sandbox does not list the devices.

What the base system's coordinator read in Chromium's source, not tried yet:

- the build flag for that interface has to be on for arm64
- the graphics process may open only the files on a list, and the decoder's devices are missing from it on a desktop Linux
- the names under which it looks for a decoder

It is part of our own build of the engine (the page of T1659, its later steps). The first proof runs on a ready-made engine (T2054) and cannot have it.

A full build of Chromium is never made on the owner's Mac. The question of a rented or bought machine goes to the owner when the steps before it are through.

## Done when

- [ ] Our own build of the engine decodes H.264, HEVC, VP9 and AV1 in hardware on an Apple Silicon Mac, where the decoder has the format, seen by playing a film in our browser
- [ ] The same build decodes in hardware on a PC with an Intel, AMD and Nvidia card, or the page says for which it does not and why
- [ ] Our change is one small patch each release carries by itself, with a check that is red without it
- [ ] The text for Chromium's own project has been read by the owner before it is sent
