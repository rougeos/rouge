---
id: T675
title: Pictures and PDF pages: the base's confined helper that gives pixels
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T07:23Z
---

## Goal

One small helper of the base turns a file nobody vouches for (a picture, or a page of a PDF) into raw pixels, always confined, and gives an error when it cannot confine.

Quick Look, Files' thumbnails and the artwork of what is playing (T555) all use it, instead of each decoding on its own.

Why, from T640: the image's picture library confines its decoders by default, but silently stops confining in a unit with RestrictNamespaces=yes or a system-call filter. It also reads a picture's color profile in the calling program, and it does not read PDF.

The shape (T640's answer):

- In: an open file, a page, the longest side wanted. Out: width, height, raw pixels. Never a PNG to parse again.
- A fresh sandbox for each file, holding that file only: no network, no bus, a system-call filter, a memory limit and a time limit. The size is reduced inside.
- The app starts it as its child and cancels by ending it.
- A PDF page goes through Poppler's command, started and not linked (Poppler is GPL, our code is MIT).

## Done when

- [ ] A probe in the decoder's place reaches nothing of the account, no bus and no network, on both architectures; the same probe unconfined reaches them
- [ ] In a unit where the sandbox cannot be made, the helper gives an error and no pixels
- [ ] A JPEG, a PNG, an AVIF and a page of a PDF come out at the asked size, within the limits; a file made to run for ever is stopped
- [ ] The start cost per file is measured on the x86_64 test machine, and a page of thumbnails with it
- [ ] Both outside harnesses have read it
- [ ] The apps and desktop coordinators have the interface in a doc

## Log

- 2026-12-23T07:19Z Coordinator, seen on the x86_64 test machine while running T640's check: Poppler's pdftocairo spins at full processor use for ever once its reader has closed the pipe
  - Cause: a systemd unit ignores SIGPIPE by default (IgnoreSIGPIPE=yes), the program inherits that, and it retries a write that can only fail. Two minutes at 100 % when it was ended
  - So the helper sets SIGPIPE back to its default before it starts a decoder, and its time limit is not optional. A test: the reader goes away in the middle, and no process of the helper is left a second later
- 2026-12-23T07:23Z started
- 2026-12-23T07:23Z Coordinator: started with the agent that did T640. First the interface as a document, sent to the apps and the desktop before any code
  - Quick Look's need (T102): an open file and a target size; 100 ms for a 24-megapixel JPEG shown at about 1040 by 650. At full size it takes 131 to 144 ms, so decoding at a reduced size is looked at
- 2026-12-23T07:23Z Taken: the interface first, as os/docs/picture-helper.md on base/picture-helper, sent to the coordinator before the program.
  - Added from Quick Look (T102): an open file and the size of its picture area; 100 ms for a 24-megapixel JPEG at about 1040 by 650. So: can a JPEG be decoded at a reduced size directly, and at what cost.
  - The x86_64 figures of T640's check are read.
