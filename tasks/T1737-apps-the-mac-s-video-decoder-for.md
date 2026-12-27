---
id: T1737
title: Apps: the Mac's video decoder for sandboxed apps
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T13:29Z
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

## Answer

- 2026-12-27T13:28Z option 1: Yes: an app that may use the graphics card may also use the video decoder (Recommended); What's the missing piece we need for browsers/VLC? We need all videos apps to do hardware decoding.

## Thread

- 2026-12-27T13:29Z agent: The missing piece is a translator. A Mac's decoder is a device of its own, and it speaks a newer language than the one browsers, VLC and mpv use to ask for hardware decoding.
  - Players built on GStreamer speak the newer one already, so your yes is enough for them.
  - For the others, a small library has to sit inside the app's own environment, where only Intel's and Nvidia's have a place today. One exists as open source. Its license is GPL 3, so whether we use it, write our own or go another way comes back to you as a question, with a recommendation.
  - Our own browser is easier: its engine can speak the newer language itself when it is built that way.
  - On PCs the access is there already, but it does not follow that every app uses it: browsers on Nvidia cards are known to be difficult. So T2071 checks each video app on each kind of computer, starting with the test PC.

## Done when

- [x] The owner has ruled
- [ ] On a yes: an app gets the decoder and never the camera, by our patch to Flatpak and a rule that marks the decoder's files; a test holds it to that
- [ ] A video app from Flathub plays a film with the decoder on the M1

## Log

- 2026-12-26T17:33Z asked: May apps on a Mac use the Mac's video decoder? The decoder is a part of the chip that does one thing: it turns a video file into pictures. Without it the processor does that work, and the battery empties faster while a film plays. Today no app may use it, because we start from "block everything". It is a device of its own, so it needs your word. How it would work: an app that may already use the graphics card may also use the decoder. Nearly every app that shows something has the graphics card. The camera is a separate device and stays closed until the person says yes. Example: a video player from Flathub plays a film. With a yes it uses the decoder, and the person sees no question. With a no it plays the same film with the processor. - Which apps gain at once: video players built on GStreamer, such as Showtime and Clapper. - Which do not yet: browsers, mpv and VLC. They need one more piece, and I would bring that to you separately. - What it risks: the decoder is shared by all apps, as the graphics card is. I write that part to you in the chat, since this page is public. - What it costs: a small change of ours to Flatpak, to keep up to date. (1: Yes: an app that may use the graphics card may also use the video decoder (Recommended); 2: Yes, but with a switch of its own that the person sees when the app first starts; 3: Not for now: films play with the processor)
- 2026-12-27T13:28Z answered: option 1 (Yes: an app that may use the graphics card may also use the video decoder (Recommended)); What's the missing piece we need for browsers/VLC? We need all videos apps to do hardware decoding.
- 2026-12-27T13:29Z checked: The owner has ruled
- 2026-12-27T13:29Z started
- 2026-12-27T13:29Z The owner's answer is recorded as D442. The goal for every video app is T2071.
  - What is left here: the decoder is given with the graphics card, by a patch of ours to Flatpak and a rule that marks the decoder's files; it opens once the decoder's driver is ready for apps (T603).
