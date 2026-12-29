---
id: T2627
title: Video: a player in the framework, from the file to the surface
status: done
owner: t2627-video-player
area: kit
created: 2026-12-29
updated: 2026-12-29T18:47Z
parent: T1749
---

## Goal

An app opens a local video and plays it: picture and sound together, pause, seek, the end, position and duration.

This is stages 1 and 2 of the study (kit/docs/proposals/video-playback.md): the package asks for sound when the app says it plays sound, and a crate of the framework, loaded on first use, plays the file with GStreamer from the apps' runtime.

The list of decoders is the crate's own (D479): free formats, and H.264 and H.265 on the video chip. It never loads the GPL build of the decoders into the app.

## Done when

- [x] A hosted check plays a generated clip through play, pause, seek (also while paused) and the end, and is seen red with late sound and with a seek that keeps old pictures
- [x] A stream outside the list is told as unsupported, also where the runtime could decode it
- [x] An app that plays no video loads nothing of it

## Log

- 2026-12-29T14:42Z started
- 2026-12-29T14:42Z Plan: kit/crates/video loads GStreamer at run time with dlopen (no build dependency, no new crate). The check installs Fedora's GStreamer in the workflow's container (setup-fedora.sh).
- 2026-12-29T14:47Z Stage 1 and the crate are pushed to kit/t2627-video-player (e1b4959c74). First hosted run of the check started.
- 2026-12-29T14:55Z Hosted run gh-52545453079: the video check passed, 30 of 30, and clippy. Fault runs (late sound, seek without flush, no decoder list) started.
- 2026-12-29T14:58Z Seen red as wanted: sound 120 ms late (3 sync lines, run gh-52546248689); seek without flush (6 lines, gh-52546277207); no decoder list (JPEG and AAC play and FFmpeg is loaded, gh-52546308048). Green without faults, with the CLI tests 72 of 72 (gh-52546336079). A kit workflow run is started on the branch.
- 2026-12-29T15:34Z Kit workflow run 52547009164 on 9eee929809: every counted job passed, unit-rust with the video stage among them. x86_64 was still running.
- 2026-12-29T15:35Z Stages 1 and 2 are read by the coordinator and taken for a joint branch (9eee929809). The branch's run: 25 parts green, none red, x86_64's build still open.
  - Sound in AAC stays off the app's list: the runtime's plugin for it loads the GPL build of FFmpeg where the extra codecs are installed (D479). It goes to the system's decoder (T2628).
  - Not shown yet: a real sound output, the video chip, H.264, our surface on a screen.
- 2026-12-29T15:35Z checked: A hosted check plays a generated clip through play, pause, seek (also while paused) and the end, and is seen red with late sound and with a seek that keeps old pictures
- 2026-12-29T15:35Z checked: A stream outside the list is told as unsupported, also where the runtime could decode it
- 2026-12-29T17:01Z checked: An app that plays no video loads nothing of it
- 2026-12-29T18:47Z done

## Result

On main with the desktop's 74th build (6e252fc20d). Not shown yet: a real sound output and a video chip, which T2636 has.
