---
id: T2642
title: Video: the framework's player uses the system's decoder
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T00:34Z
parent: T1749
---

## Goal

On a computer without a video chip, and in a virtual machine, an app's video in H.264 or H.265 plays through the system's own decoder (T2628, D479).

The framework's player finds the compressed video, hands it to the decoder's program and shows the pictures it gets back. An app's author notices nothing of it.

## Done when

- [x] A file in H.264 and one in H.265, each with AAC sound, play, pause, seek and reach their end through the decoder, with the picture and the sound together
- [x] The chip's way comes first where there is one, and the decoder's only where the player has no other
- [x] Pictures of 8 and of 10 bits have the right colors, read back from the drawn frame
- [x] A decoder that is busy, that ends in the middle or that sends nonsense gives the app one clear state and never stops it
- [x] Checked on both processors, each check seen red with its fault

## Log

- 2026-12-29T18:38Z started
- 2026-12-29T18:38Z Way into the player, chosen before building:
  - An element of the player's own, made of two pads with our own chain and event functions on an empty bin (no GObject class, no plugin, no appsrc). decodebin is told (autoplug-continue) to stop at the demuxer's parsed stream for H.264, H.265 and AAC where no chip decoder is to be tried, and that pad goes into our element, which talks to the service and pushes pictures (NV12) and samples (f32) on to the sinks as before.
  - Why: flush, segment, end of stream and tags stay in the stream and in order, so clock, seek (also paused), preroll, end and position remain GStreamer's. An appsink and an appsrc would be two chains whose seeks and ends we would have to keep together by hand.
  - The demuxer's codec data is the protocol's config, so no parser is added.
- 2026-12-29T18:59Z Built and on kit/t2642-video-decoder: the client, the element, the stand-in check (tests/system.rs).
  - First hosted runs: play, pause, seek, end and sync pass through the stand-in; the faults show one state each. Now: both processors, the window check's drawn colours, and the base's real service built in a job.
- 2026-12-29T19:47Z Moved to the base's new branch (base/video-decoder, 3f50875ef7): protocol taken unchanged, the three behaviour changes followed, each with a check.
  - Stand-in check green on arm64 (52595880811) and x86_64 (52595936571): 67 system checks, 13 unit tests, 43 play checks, three times each.
  - Real service green on both (52595906923, 52595962490): 96 system checks. NV12 conversion medians: 1080p 0.3-0.4 ms (8 bits), 1.3-1.7 ms (10); 4K 1.3-1.6 ms (8), 5.1-6.6 ms (10).
  - Fault runs red as meant: 52594377050, 52594406481, 52594434405, 52597109211, and the drawn colors with swapped chroma and low byte (52597203810).
- 2026-12-29T20:08Z Window part with the real decoder passes on arm64 (52599802757) and x86_64 (52599819543): 8 and 10 bit colors read back from the drawn frame. Its first run failed because the check's clips named no colors (the check's fault, fixed).
  - Final head: stand-in check green on arm64 (52602094979) and x86_64 (52602110623): 67 system checks, 13 unit tests, 43 play checks, three times each; last fault runs red (52602079312).
  - Branch kit/t2642-video-decoder, for the coordinator to review.
- 2026-12-29T20:08Z checked: A file in H.264 and one in H.265, each with AAC sound, play, pause, seek and reach their end through the decoder, with the picture and the sound together
- 2026-12-29T20:08Z checked: The chip's way comes first where there is one, and the decoder's only where the player has no other
- 2026-12-29T20:08Z checked: Pictures of 8 and of 10 bits have the right colors, read back from the drawn frame
- 2026-12-29T20:09Z checked: A decoder that is busy, that ends in the middle or that sends nonsense gives the app one clear state and never stops it
- 2026-12-29T20:09Z checked: Checked on both processors, each check seen red with its fault
- 2026-12-29T20:10Z Read by the coordinator and accepted in its form. A last round: an empty buffer and a time below zero are taken well, an app hears "busy" apart from "unsupported", and a change of the protocol runs our checks. It lands after the base's protocol is on main. A sandboxed app cannot reach the decoder yet; that is asked of the base.
- 2026-12-29T20:11Z From the base: version 1 of the protocol is not final. This waits for the base's word that the protocol is fixed. Every app that asks for the decoder in its package gets it (D479): the base adds the socket's name first, then our generator the line.
- 2026-12-29T20:11Z blocked: The base's word that the decoder's protocol is final and on main.
- 2026-12-29T20:14Z Coordinator's last round: joint-76 merged; an empty buffer is passed over, a time below zero is none, a busy state, the protocol in the kit workflow's paths (and in built.sh's key, which its test asked for). Checks and fault runs started on both processors.
- 2026-12-29T20:34Z Last round green on both processors: stand-in 52604444236 / 52604536916 (69 system checks, 15 unit tests, 43 play checks, three times each; clippy with and without features, notices, plan test), window 52604475665 / 52604569547 (35 video lines, busy among them), real service 52604507111 / 52604598609 (96 checks).
  - Faults red: 52604624882 (empty buffer, time below zero, busy as unsupported), 52604654661 (node-host says unsupported for busy). Waits for the base's protocol on main.
- 2026-12-29T20:37Z Last round read and kept (61a20aaeec): an empty buffer is passed over, a time below zero is no time, a busy decoder is a state of its own that nothing retries by itself, and the base's protocol is among what the kit workflow and its build key watch. Green three times on both processors, 96 checks with the real service. It lands once the base says that the protocol is final and it is on main.
- 2026-12-29T21:01Z The base settles version 2 of the protocol before it lands. Our half waits for its page and is then fitted to it.
- 2026-12-29T22:03Z Version 2 of the decoder's protocol is settled. The player is refitted to it now, for the 78th.
- 2026-12-29T22:05Z unblocked
- 2026-12-29T22:05Z Refitting to version 2 of the decoder's protocol, on kit/t2642-video-decoder (where the player is).
- 2026-12-29T22:58Z Fitted to version 2 of the protocol; main with the 76th merged; kit.decodesVideo added to the package's declaration. Head e9f8111012 on kit/t2642-video-decoder.
  - Stand-in check green: arm64 52630358004, x86_64 52629421373 (95 system checks, 26 unit tests, 43 play checks, three times each). One arm64 run (52629397271) had one play check off by 1.3 ms in sound and picture; the same code passed again.
  - Window green: arm64 52624716715, x86_64 52624747246. Each new check seen red with its fault.
  - Not run against the real service with version 2.
- 2026-12-29T22:58Z The player speaks version 2 of the protocol, and a package can ask for the decoder with one line. Checks are green on both processors against a stand-in. Next: the coordinator reads it for the 78th; a run against the real service waits for the base's half on main.
- 2026-12-29T23:00Z Last points from the base: a connection closed before any answer is tried once more and then taken as no decoder; the making-an-app page says whom another app asks.
- 2026-12-29T23:35Z Closed before any answer: once more after 500 ms, then as no decoder; a failed or closing player asks nothing more; head d5d0e0be6f, stand-in checks pass 3x on both processors (runs 52635390725, 52635414155), faults red (run 52635435105); kit workflow 52637394092 started.
- 2026-12-29T23:48Z Read whole by the coordinator at d5d0e0be6f: the client, the element, the pictures and the packaging. Nothing to change. It joins once the base's half of version 2 is on main and its own whole run is read.
- 2026-12-30T00:33Z kit workflow 52637394092 on d5d0e0be6f: success, every job that ran, both processors; arm64 behaviour 7346 PASS, 0 FAIL, 1 KNOWN, 5 UNJUDGED (launches and drag checks, none of the video's).
- 2026-12-30T00:34Z Its whole run on the branch is green (52637394092), on both processors. It waits for the base's half on main.
