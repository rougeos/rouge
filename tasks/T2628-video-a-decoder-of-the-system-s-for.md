---
id: T2628
title: Video: a decoder of the system's for computers without a video chip
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T23:53Z
parent: T1749
---

## Goal

A computer without a video chip, or a virtual machine, plays H.264 and H.265 too (the owner's decision D479).

The decoders belong to the system and run as a program of their own: an app hands over compressed video and gets pictures back. No GPL code is loaded into the app.

It begins with a page: how an app reaches it, what one app can use up, how the program is shut in, and what it costs to pass pictures between two processes, measured. The framework's player (T2627) is its first user and does not wait for it.

## Done when

- [x] The page is written and the way is agreed with the kit coordinator
- [ ] The program decodes H.264 and H.265 for the framework's player on a machine without a video chip
- [ ] It has no access to files or the network, and one app cannot stop another's video
- [ ] Both outside reviews are read before it lands

## Log

- 2026-12-29T15:35Z From the player (T2627): this decoder also takes sound in AAC.
  - Most phones and cameras record H.264 or H.265 with AAC. The runtime can decode AAC, but its plugin loads the GPL build of FFmpeg into the app where the extra codecs are installed, which D479 rules out.
  - Until it is there, the player tells such a file as unsupported, also on a computer whose chip decodes the picture. So this decoder is needed on every computer, not only on those without a chip.
- 2026-12-29T15:37Z From Kit (the player, T2627): the system's decoder is to take AAC sound as well, on every computer, so that phone videos play without the GPL decoder being loaded into an app.
- 2026-12-29T15:37Z started
- 2026-12-29T15:38Z Design page: reading done; measuring the cost of passing pictures between two processes in a throwaway trial
- 2026-12-29T16:11Z Design page written and handed to the coordinator. Measured on arm64: a decoder in another process hands a picture over in under 0.5 ms at the median, 4K included; x86_64 not measured
- 2026-12-29T16:12Z The page is written. An app's player hands compressed video and sound to a service of the person's, one shut-in process for each stream, and gets pictures back in shared memory.
  - Measured on ARM: under half a millisecond per picture for the way between the two programs, 1 to 5 % more processor time at 4K, no clear difference at 1080p.
  - FFmpeg's own decoders for these formats are under the LGPL, so no GPL code is needed at all.
  - The Kit coordinator is asked about the player's side, the lead about the right for apps.
- 2026-12-29T16:12Z started
- 2026-12-29T16:12Z Pieces 1 and 2 begun: a decoder element of our own and the media service, test image only.
- 2026-12-29T16:12Z The page is agreed with the kit coordinator: the framework's crate takes the compressed stream out and puts pictures and sound back in, with no plugin.
  - Asked for in the protocol: a number for each seek and for each pool of pictures, so that nothing old is taken for new; and that size and profile are judged from the stream itself.
- 2026-12-29T16:12Z checked: The page is written and the way is agreed with the kit coordinator
- 2026-12-29T16:12Z The lead's word: the program apart stays, although no GPL code is needed, and an app that asks for the decoder in its package gets it without a question to the person. Both are in D479's record. The element and the service are being built.
- 2026-12-29T16:12Z checked: The page is written and the way is agreed with the kit coordinator
- 2026-12-29T17:29Z Decoder element and service built in the test image's list; tests pass in the build sandbox on arm64, both architectures resolve. Still to do: units' shut-in and per-app shares (piece 3), the player (piece 4).
- 2026-12-29T17:32Z Pushed base/media-decoder; fuzz runs clean. No image built yet: units untried under systemd.
- 2026-12-29T17:33Z The decoder's program and its library are built on ARM: H.264, H.265 and AAC, nothing else, and without any GPL part, which the build checks. 23 tests pass and four minutes of broken streams did not make it fall over.
  - 1080p at 30 pictures a second takes 5 to 6 ms of processor time a picture.
  - Next: the program is shut in and each app gets a share; then both outside readings. It is in no image yet.
- 2026-12-29T17:34Z Kit read the protocol. Six changes are agreed: a paused stream is not ended, sound names the order of its channels, the picture says its primaries and whether it is interlaced, a time can be none, and a stream goes on after its end when a person seeks back.
- 2026-12-29T17:34Z Piece 3 taken up; first the protocol changes from the desktop's reading.
- 2026-12-29T17:41Z Protocol changes from the desktop's reading pushed on base/media-decoder as 9984cdbfc4; piece 3 goes on.
- 2026-12-29T18:01Z Piece 3 code pushed (closing and shares, tests red first); trial under systemd next.
- 2026-12-29T18:34Z Piece 3 tried on an arm64 image under systemd: shut in, shares and limits behave as planned; x86_64 element built on a hosted runner. Prompt for the outside readings is ready, not sent.
- 2026-12-29T18:35Z Read whole by the coordinator: the decoder closes itself before it reads a byte, and each app has its own share of the streams.
  - One repair before the outside readings: a connection that has not yet said what it wants counts in the share too.
  - Then both outside readings and the first image with it. The protocol is with the desktop, for the player.
- 2026-12-29T18:35Z Next: places for openings, a clean branch base/video-decoder, the two outside readings.
- 2026-12-29T19:21Z base/video-decoder pushed (3f50875ef7): four openings an app, review points repaired, readings judged locally; arm64 tests and VM trial pass. Image run 52595149341 started.
- 2026-12-29T19:21Z Coordinator: the system's decoder is read and accepted on its clean branch base/video-decoder (3f50875ef7), in the TEST image only.
  - Its image run is 52595149341, not read yet.
  - Review points are repaired, each with a test.
  - Before third-party apps may use it, one more point of its design is settled.
- 2026-12-29T20:13Z A follow-up on the decoder's protocol is being worked on a local branch
- 2026-12-29T20:44Z Local branch ready for the coordinator to read: the memory of the pictures is the app's own, and a picture says its pixel's shape (protocol 2). Tests pass on arm64; not yet in an image
- 2026-12-29T21:02Z Repairing the review points on protocol 2, local branch.
- 2026-12-29T22:01Z Coordinator: the image run of the decoder's elements is green on x86_64 (52595149341): built, service check passed, lint passed, both product images within their size limits. The next version, with the review points repaired, follows.
- 2026-12-29T22:01Z Review points repaired on the local branch; unit tests, fuzzers, element build and an arm64 virtual machine trial run. x86_64 not tried yet.
- 2026-12-29T22:01Z A Flatpak app cannot reach the decoder's socket yet: the permission ceiling has no line for it. Needs a decision before the player work.
- 2026-12-29T22:02Z Coordinator: version 2 of the protocol is repaired after both readings and accepted. An app now gives the memory that its pictures are written to. Tried on arm64 in a virtual machine: 1080p, 4K, changes of size, seeks; decoding costs the same as before.
  - Next: the grant that lets our own video player, and no other app, reach the decoder. Not tried yet: x86_64 with version 2, and a real sandboxed app.
- 2026-12-29T22:07Z Branch base/video-grant: the video player's grant to the decoder's socket, TEST image only, with its rows (F36). Trial runs next.
- 2026-12-29T22:47Z Player's grant on an arm64 virtual machine: the seven rows of F36 pass, and were seen red without the change and with the rules spoiled. x86_64 runs under way.
- 2026-12-29T23:13Z base/video-grant: x86_64 whole Flatpak part passed (35 results) and the new rows were seen red; arm64 rows pass on a virtual machine. Ready for the coordinator to read; not in an image run yet.
- 2026-12-29T23:24Z The player's grant is read and accepted for image 31: the decoder's socket and nothing else, in the test image only.
- 2026-12-29T23:53Z The player's test row is named F37 from image 31 on; F35 and F36 are the X11 apps' rows.
