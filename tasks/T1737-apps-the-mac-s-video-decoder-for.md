---
id: T1737
title: Apps: the Mac's video decoder for sandboxed apps
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T17:33Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T603
---

## Goal

A film played in an app on a Mac uses the Mac's own video decoder, so that the battery lasts longer and the processor stays free.

The decoder works on our system since 2026-12-24 (T603, first stage), but no sandboxed app may use it. Whether apps may is the owner's ruling, as for every kind of device (D184).

## Choice

May apps on a Mac use the Mac's video decoder?

The decoder is a part of the chip that does one thing: it turns a video file into pictures. Without it the processor does that work, and the battery empties faster while a film plays.

Today no app may use it, because we start from "block everything". It is a device of its own, so it needs your word.

How it would work: an app that may already use the graphics card may also use the decoder. Nearly every app that shows something has the graphics card. The camera is a separate device and stays closed until the person says yes.

Example: a video player from Flathub plays a film. With a yes it uses the decoder, and the person sees no question. With a no it plays the same film with the processor.

- Which apps gain at once: video players built on GStreamer, such as Showtime and Clapper.
- Which do not yet: browsers, mpv and VLC. They need one more piece, and I would bring that to you separately.
- What it risks: the decoder is shared by all apps, as the graphics card is. I write that part to you in the chat, since this page is public.
- What it costs: a small change of ours to Flatpak, to keep up to date.

1. Yes: an app that may use the graphics card may also use the video decoder (Recommended)
2. Yes, but with a switch of its own that the person sees when the app first starts
3. Not for now: films play with the processor

Lean: 1

## Done when

- [ ] The owner has ruled
- [ ] On a yes: an app gets the decoder and never the camera, by our patch to Flatpak and a rule that marks the decoder's files; a test holds it to that
- [ ] A video app from Flathub plays a film with the decoder on the M1

## Log

- 2026-12-26T17:33Z asked: May apps on a Mac use the Mac's video decoder? The decoder is a part of the chip that does one thing: it turns a video file into pictures. Without it the processor does that work, and the battery empties faster while a film plays. Today no app may use it, because we start from "block everything". It is a device of its own, so it needs your word. How it would work: an app that may already use the graphics card may also use the decoder. Nearly every app that shows something has the graphics card. The camera is a separate device and stays closed until the person says yes. Example: a video player from Flathub plays a film. With a yes it uses the decoder, and the person sees no question. With a no it plays the same film with the processor. - Which apps gain at once: video players built on GStreamer, such as Showtime and Clapper. - Which do not yet: browsers, mpv and VLC. They need one more piece, and I would bring that to you separately. - What it risks: the decoder is shared by all apps, as the graphics card is. I write that part to you in the chat, since this page is public. - What it costs: a small change of ours to Flatpak, to keep up to date. (1: Yes: an app that may use the graphics card may also use the video decoder (Recommended); 2: Yes, but with a switch of its own that the person sees when the app first starts; 3: Not for now: films play with the processor)
