---
id: T1749
title: Video needs playback of a local document with synchronized sound and picture
status: in-progress
owner: t1749-video-study
area: kit
created: 2026-12-26
updated: 2026-12-29T10:40Z
parent: T504
---

## Goal

Video can receive a local read-only document through kit.opens. The surface can display frames, and the system package can control an existing player. Neither supplies playback of that document.

Show the smallest Kit example that plays a generated local clip with numbered frames and timed clicks. Keep it usable offline and preserve the original file name bytes. The choice of decoder and public interface is open.

Check how this app requests sound output under D190. Generated package metadata currently requests Wayland and DRI. Coordinate with OS on T1740 and any missing runtime support. The example needs no server or account.

## Done when

- [ ] Open the document and keep picture and sound together through play, pause, seek and end. Expose position and duration. A seek discards frames from the old position.
- [ ] Report unsupported content. Closing or changing the document releases its resources and stops its sound.
- [ ] Verify the packaged example on both targets and tell Apps which formats and sound settings worked.

## Log

- 2026-12-26T18:10Z Taken into the plan, after the present builds.
  - It begins with a page, not code: which decoder, from where and under which license, and what the package needs for sound (T1740). Which formats may be played is a choice for the owner, as it was for the web view's engine.
  - The frames have a way to the screen already (the surface element). The clock that keeps sound and picture together, and a decoder that uses the graphics chip in a sandbox, are the open parts.
- 2026-12-29T10:36Z assigned: t1749-video-study
- 2026-12-29T10:40Z started
- 2026-12-29T10:40Z Read: the pinned SDK's Platform (the apps' runtime) has GStreamer, FFmpeg without H.264 and H.265 decoders, libva; codecs-extra adds them as a GPL build. The page and one hosted proof with GStreamer follow. The package asks for no sound socket today.
