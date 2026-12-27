---
id: T2078
title: Video: a translator of our own between apps and a Mac's decoder
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T15:37Z
parent: T2071
---

## Goal

VLC, mpv and other players use a Mac's video decoder, with nothing changed in them.

They ask for hardware decoding in one language (VA-API), and a Mac's decoder speaks another (the kernel's interface for stateless decoders). This is the piece between the two: a library of our own, under MIT, that the system gives to every app at once.

The owner chose our own over an existing library under GPL-3.0 on 2026-12-27 (D444): "Yes, let's write our own then."

Whoever writes it has not read the source of the existing one, and does not read it.

## Done when

- [ ] A short design: what each format needs, how a picture reaches the app without a copy, how it is tested without a Mac, and the order of the formats
- [ ] It plays H.264, HEVC and VP9 against a made-up decoder in a virtual machine, and refuses damaged video without a crash
- [ ] Every app gets it through one piece that the system supplies; no app is changed
- [ ] VLC and mpv from Flathub play a film with the decoder on the M1
- [ ] Read by both outside readers: it reads untrusted video inside apps

## Log

- 2026-12-27T13:49Z started
- 2026-12-27T13:49Z Design round started: reading the VA-API headers, the kernel's headers and documentation; no source of the existing library is opened.
- 2026-12-27T13:52Z Change of plan, from the coordinator: the goal is every H.264 and HEVC film the chip can decode; the rest is refused at the start.
  - The design names the border between the common part and the formats, so that a second agent can take one format.
  - Read so far: the kernel's and VA-API's headers and the kernel's documentation, side by side.
  - Next: a small recording driver, to see which calls and fields the players really send.
- 2026-12-27T14:01Z A small recording driver ran under VLC 3.0.24, mpv 0.40 and FFmpeg 7.1 in a container. It decodes nothing; it writes down what they ask.
  - All three want a picture's memory before they name a codec. VLC makes 46 pictures at once for the HEVC clip and cycled through 42.
  - VLC never waits for a picture before it shows it, so our library has to wait.
  - Written in Rust it is 333 KB, exports one name, and needs nothing newer than glibc 2.33. The oldest runtime in use on Flathub is Freedesktop 21.08.
  - Next: field-coded and 10-bit films, then the design page.
- 2026-12-27T14:11Z The design stands: build/t2078/design.md. HEVC first, H.264 beside it by a second agent, VP9 third.
  - The border between the common part and the formats is one trait: bytes in, bytes out, no system calls. One file a format.
  - Tried: after a failure in mid-film neither mpv nor VLC goes back to the processor. At the first picture mpv does, VLC does not. So a film is refused when the decoder is opened, or not at all.
  - Tried: FFmpeg leaves two header fields empty, so we read the slice headers ourselves.
  - Going on with stage 1: the common part and plain HEVC, on base/video-translator.
- 2026-12-27T14:14Z The design is accepted by the coordinator; stage 1 begins (the common part and plain HEVC).
  - Added by the coordinator: the parts that read film data forbid unsafe code, and a check holds that.
  - Added: one fuzz target a format from the start; recorded calls of the public films stay out of the repository; a film of absurd size is refused before the kernel is asked.
  - The second agent starts on H.264 when the border is pushed.
- 2026-12-27T14:20Z Interlaced H.264: nothing a player says before the first picture tells it from a progressive film (tried with VLC 3.0.24 and mpv 0.40.0, on interlaced frames and on separate fields).
  - When every picture is refused, mpv goes over to the processor after 3 or 4 errors.
  - VLC does not go over: all pictures failed and none was taken for display.
  - Still to try: failing at an earlier call of the picture.
  - Stage 1: the border to the formats, the bit reader and the HEVC structures are written, not compiled yet.
- 2026-12-27T14:27Z Stage 1, first part pushed to base/video-translator (f040d31cb): the border to the formats, the bit reader, and HEVC's translation (Main and Main 10).
  - Passed: 9 tests, the linter, and one minute of the HEVC fuzz target (4.1 million inputs, no fault).
  - A stray unsafe line outside the border folder stops the build; tried.
  - Not tried yet: a real film, a player, or any decoder. The driver's own part comes next.
  - The second agent can start on H.264; what it must know is in os/video-translator/README.md.
- 2026-12-27T14:32Z Pushed 870b04e17: a format's start now also returns a plain sequence of the film's size and depth.
  - The decoder then names its own buffer size, and refuses a film beyond it before the first picture.
  - V4L2's structures and call numbers are in, held against a C compiler.
  - Next: the calls to the kernel, the pictures' memory, and libva's side.
- 2026-12-27T14:40Z The kernel's virtual decoder can be loaded on GitHub's hosted machines, x86_64 and arm64 (run 52123738234).
  - So the test with real players needs no virtual machine of ours.
  - That run is red only because its script called a tool that was not installed; the check job in it passed, with a minute of fuzzing.
  - Written since: the kernel's calls, opening the decoder, picture memory, and one film's queue. They compile; nothing has run them yet.
- 2026-12-27T14:58Z Interlaced H.264 in VLC: no way found to make it go over to the processor by itself.
  - Tried on the stub: refusing at the start of a picture, at its parameters and at its hand-over, each with six error codes. VLC 3.0.24 kept asking each time and took no picture for display.
  - mpv does go over after 3 or 4 errors.
  - The driver's own part is pushed (83132d438): libva's calls, the queues and the pictures' memory. A run with the kernel's virtual decoder is under way (52125547568).
- 2026-12-27T15:08Z First runs with the virtual decoder: libva loads the driver, and with the call tracer FFmpeg decoded its 10 pictures through it (run 52126783193).
  - At full speed with the kernel's traces switched on, FFmpeg hung. The thread that had handed over the first picture was gone, so a fault inside the kernel's tracing is suspected, not yet shown. The next run checks that (52127348330).
  - An agent waits in the queue for the shared light slot for several minutes at times (five were waiting at 06:53).
- 2026-12-27T15:10Z A whole film goes through the driver with the kernel's virtual decoder: FFmpeg, 50 of 50 HEVC pictures without an error, on x86_64 and arm64; copied to the processor they are 50 different pictures (run 52127348330).
  - The virtual decoder decodes nothing, so this shows the way through, not that a picture is right.
  - The hang was in the kernel, not in the driver: the virtual decoder's trace of an optional control that a request leaves out reads address 0. The test now leaves those two traces off.
  - The pictures' parameters agree with GStreamer's but for the order of the list of earlier pictures. A comparison by meaning, over all of HEVC's controls, runs next.
- 2026-12-27T15:21Z mpv plays an HEVC film through the driver on the virtual decoder: 50 of 50 pictures by the decoder, x86_64 and arm64 (run 52128927970).
  - Two 8-bit films give the decoder the same as GStreamer does, 98 fields over 50 pictures. Two fields differ and cannot be known through libva; the README says why nothing is lost.
  - Not yet: a 10-bit film with many tools is refused by the driver at each picture, and VLC did not get as far as the driver on the test's virtual screen. Both are being looked into.
  - Found by reading and fixed: a slice list with one entry point only, and a decoder that takes one slice at a time but also offers whole pictures.
- 2026-12-27T15:24Z 4:2:2 films (many cameras record them) are a later step for both formats, after the first try on a Mac: the pinned library has a profile for each.
- 2026-12-27T15:37Z The comparison with GStreamer found a real fault of ours: HEVC's scaling lists were turned from the film's order into rows a second time. libva already has them in rows. Every film with such lists would have shown damaged pictures. Fixed, with a unit test; a film with lopsided lists now goes through the test.
  - Also fixed: Main 10 was offered by a decoder that opens for 8 bits only, so a 10-bit film was refused at its first picture. Now a profile is offered with all its depths or not at all, and FFmpeg goes on with the processor (run 52129977729).
  - The two short-term lists, even spacing without tiles, and zeros after a slice agree with GStreamer now, over four 8-bit films.
  - Formats can name the kernel's menus that they want to ask (asked for T2088): commit 96b8c8a03.
  - Open: on x86_64 one run hung at its last picture when slices went one by one, and the virtual decoder did not answer any program after that. It is being repeated.
