---
id: D479
title: Video plays on the video chip where there is one, and otherwise with decoders that the system provides
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D442]
specs:
  - kit/docs/proposals/video-playback.md
---

# D479: The chip first, then the system's decoders

An app built on our framework plays the free formats and also H.264 and H.265, which most phones and cameras record. The computer's video chip decodes them where it can. Where it cannot, as in a virtual machine, the processor does, with decoders that belong to the system. The framework holds no code under the GPL and loads none.

**Status:** decided on 2026-12-29 by the owner, in answer to task T1749. Not built.

## The question

[D442](D442-apps-decode-video-in-hardware.md) says that every app that plays video should decode it in hardware. A virtual machine, and a computer without such a chip, can then not play what phones record. The free programs that decode H.264 and H.265 on the processor come to us in a build under the GPL, and [D477](D477-gpl3-with-permissive-kit-and-cla.md) keeps the GPL out of the framework.

## Options considered

1. Free formats only (WebM, AV1, VP9).
2. Also H.264 and H.265, on the video chip only. The coordinator leaned to this one.
3. Also H.264 and H.265 on the processor, with the GPL code loaded into each app that plays video.
4. The owner's own (chosen): the chip where there is one, and decoders of the system for the processor.

## Why this one

The owner's words: "Could we do on processor when available, and have the system and not the framework provide the GPL codecs for the CPU?" The coordinator reads "on processor when available" as the video chip, since the second half names the CPU apart from it, and told the owner so.

Nearly every video then plays on every computer, and the framework keeps its license.

## How, as the coordinator proposes it

- The system's decoder runs as a program of its own. An app hands it the compressed video and gets pictures back. No GPL code is loaded into the app, which matters for a closed one: [D444](D444-our-own-translator-to-a-macs-video-decoder.md) set aside a GPL library for that reason.
- A damaged or hostile video then meets a small program with no access to anything, and not the app.
- It decodes sound in AAC too, which most phones and cameras record with the picture. The runtime's own plugin for it would load the GPL build into the app where that extension is installed. So the program is needed on every computer, also where the chip decodes the picture. The owner was told on 2026-12-29.
- The runtime that apps share has an extension with the same decoders, which would be loaded into the app by itself. The framework's player leaves it out.

## What it costs

- One more service to write and to keep safe: any app can reach it, so it is read by outside reviewers before it lands.
- Pictures cross from one process to another. What that costs is to be measured.
- Decoding on the processor takes more power than on the chip.

## What was found since (2026-12-29)

- **No GPL code is needed at all.** The decoders for H.264, H.265 and AAC in FFmpeg itself are under the LGPL, version 2.1 or later. The build that the apps' runtime offers is under the GPL because of other parts in it. The system's decoder uses a small build of its own, with these three decoders and nothing else.
- **The decision stands, for the other reason.** An app could load such decoders itself. The program apart stays, since a damaged or hostile file then meets something that reaches no file and no network. The lead coordinator confirmed this on 2026-12-29.
- **What it costs, measured on ARM:** less than half a millisecond for each picture on its way between the two programs; 1 to 5 % more processor time at 4K, no clear difference at 1080p. About 5 MB on the image.
- **Sound too.** The decoder takes AAC, which most phone videos have, on every computer.
- **No question to the person.** Every app that asks for it in its package may use the decoder: it takes compressed data and gives pictures or sound back, and nothing of the person's. Each app has a limit of its own. The lead coordinator decided this on 2026-12-29. Both outside reviews come before it lands.

## What it does not settle

- **Patents.** H.264 and H.265 are covered by patents in some countries, whoever supplies the decoder. A lawyer's word is needed before the first release.
- Apps that are not built on our framework bring or find their decoders as they do today.

## Links

- [The study](../kit/docs/proposals/video-playback.md); task T1749.
