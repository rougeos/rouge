---
id: T2642
title: Video: the framework's player uses the system's decoder
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T18:59Z
parent: T1749
---

## Goal

On a computer without a video chip, and in a virtual machine, an app's video in H.264 or H.265 plays through the system's own decoder (T2628, D479).

The framework's player finds the compressed video, hands it to the decoder's program and shows the pictures it gets back. An app's author notices nothing of it.

## Done when

- [ ] A file in H.264 and one in H.265, each with AAC sound, play, pause, seek and reach their end through the decoder, with the picture and the sound together
- [ ] The chip's way comes first where there is one, and the decoder's only where the player has no other
- [ ] Pictures of 8 and of 10 bits have the right colors, read back from the drawn frame
- [ ] A decoder that is busy, that ends in the middle or that sends nonsense gives the app one clear state and never stops it
- [ ] Checked on both processors, each check seen red with its fault

## Log

- 2026-12-29T18:38Z started
- 2026-12-29T18:38Z Way into the player, chosen before building:
  - An element of the player's own, made of two pads with our own chain and event functions on an empty bin (no GObject class, no plugin, no appsrc). decodebin is told (autoplug-continue) to stop at the demuxer's parsed stream for H.264, H.265 and AAC where no chip decoder is to be tried, and that pad goes into our element, which talks to the service and pushes pictures (NV12) and samples (f32) on to the sinks as before.
  - Why: flush, segment, end of stream and tags stay in the stream and in order, so clock, seek (also paused), preroll, end and position remain GStreamer's. An appsink and an appsrc would be two chains whose seeks and ends we would have to keep together by hand.
  - The demuxer's codec data is the protocol's config, so no parser is added.
- 2026-12-29T18:59Z Built and on kit/t2642-video-decoder: the client, the element, the stand-in check (tests/system.rs).
  - First hosted runs: play, pause, seek, end and sync pass through the stand-in; the faults show one state each. Now: both processors, the window check's drawn colours, and the base's real service built in a job.
