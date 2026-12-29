---
id: T1749
title: Video needs playback of a local document with synchronized sound and picture
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-29T16:12Z
parent: T504
---

## Goal

Video can receive a local read-only document through kit.opens. The surface can display frames, and the system package can control an existing player. Neither supplies playback of that document.

Show the smallest Kit example that plays a generated local clip with numbered frames and timed clicks. Keep it usable offline and preserve the original file name bytes. The choice of decoder and public interface is open.

Check how this app requests sound output under D190. Generated package metadata currently requests Wayland and DRI. Coordinate with OS on T1740 and any missing runtime support. The example needs no server or account.

## Choice

Which video files should the Video app, and every app built on our framework, be able to play?

Most phones and cameras record in H.264 or H.265. These two are covered by patents, and the free programs that decode them on the processor are under the GPL, a license we keep out of the framework.

You decided that every video app should use the computer's video chip (D442). The chip can decode these formats without any GPL code. A virtual machine, or a computer without such a chip, then can't play them.

The patent side needs a lawyer's word before launch, whichever of the last two you choose. The work starts now either way; your choice only sets the list of formats.

1. Free formats only (WebM, AV1, VP9): most videos from phones and cameras don't play
2. Also H.264 and H.265, on the video chip only: phone videos play on most computers, with no GPL code
3. Also H.264 and H.265 on the processor: nearly everything plays everywhere, with GPL code loaded into each app that plays video

Lean: 2

## Answer

- 2026-12-29T14:38Z wrote: Could we do on processor when available, and have the system and not the framework provide the GPL codecs for the CPU?

## Thread

- 2026-12-29T14:39Z agent: Yes, that works, and it is recorded as your decision (D479).
  - The video chip decodes H.264 and H.265 where the computer has one.
  - Where it has none, a decoder that belongs to the system does it on the processor.
  - That decoder runs as a program of its own, so no GPL code gets into the framework or into the app.
  - I read your "on processor when available" as the video chip. Tell me if you meant something else.
  - The word of a lawyer on patents is still needed before the first release.
- 2026-12-29T15:35Z agent: One thing that my question left out: the sound. Most videos from phones and cameras carry it in the format AAC, which is covered by patents too in some countries.
  - I treat it as you decided for the picture: the system decodes it, in the same separate program, and nothing under the GPL is loaded into an app.
  - Until that program is built, videos from most phones do not play yet, also on a computer with a video chip.
  - The player itself works in its checks, with sound and picture together: play, pause, seek and the end. The part that apps use is started now.
- 2026-12-29T16:12Z agent: A correction, from the base's study of the decoder: the parts of FFmpeg that decode H.264, H.265 and AAC are not under the GPL when they are built alone. So the system's program needs no GPL code at all.
  - Your decision stays as it is: a separate program of the system, because a damaged or hostile video then meets something that can reach nothing. Passing the pictures to the app was measured and costs almost nothing.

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
- 2026-12-29T11:28Z Study and proof on kit/t1749-video-study (kit/docs/proposals/video-playback.md).
  - Recommended: GStreamer from the apps' runtime. Proof run 52510659462: 15 passed, 0 failed; late sound and a seek without flush were seen red.
  - Owner's to choose: which formats play. Also to note: codecs-extra (a GPL build) is what would decode H.264 in software by default.
  - Not done: the feature, a real sound output, the surface and screen, hardware decoding, the packaged example.
- 2026-12-29T11:29Z asked: Which video files should the Video app, and every app built on our framework, be able to play? Most phones and cameras record in H.264 or H.265. These two are covered by patents, and the free programs that decode them on the processor are under the GPL, a license we keep out of the framework. You decided that every video app should use the computer's video chip (D442). The chip can decode these formats without any GPL code. A virtual machine, or a computer without such a chip, then can't play them. The patent side needs a lawyer's word before launch, whichever of the last two you choose. The work starts now either way; your choice only sets the list of formats. (1: Free formats only (WebM, AV1, VP9): most videos from phones and cameras don't play; 2: Also H.264 and H.265, on the video chip only: phone videos play on most computers, with no GPL code; 3: Also H.264 and H.265 on the processor: nearly everything plays everywhere, with GPL code loaded into each app that plays video)
- 2026-12-29T11:29Z The study is written and its proof ran (kit/t1749-video-study, 074146c102); read by the coordinator.
  - Way: GStreamer from the apps' runtime, in a crate of its own that an app loads only when it plays video. The sound's clock paces the pictures, and every seek empties what was waiting.
  - Proof on a hosted machine: 15 of 15 checks through play, pause and seek. Sound that is 120 ms late and a seek that keeps old pictures were both seen red.
  - Not shown yet: a real sound output and screen, the video chip, H.264, and the packaged app.
  - Which formats play is asked of the owner. The first stages do not wait for the answer.
- 2026-12-29T11:29Z assigned: kit-coordinator
- 2026-12-29T14:08Z The study and its proof are on main (72nd, 5d1470103d). The building starts once the owner has chosen the formats.
- 2026-12-29T14:38Z answered: Could we do on processor when available, and have the system and not the framework provide the GPL codecs for the CPU?
- 2026-12-29T14:39Z The owner has chosen, in the owner's words: "Could we do on processor when available, and have the system and not the framework provide the GPL codecs for the CPU?"
  - Recorded as D479: the chip first, otherwise a decoder of the system's in a process of its own. The player is being built now with the free formats and the chip; the system's decoder is a task of its own and joins later.
- 2026-12-29T15:23Z D479 is on main (038043d043).
