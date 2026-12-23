---
id: T675
title: Pictures and PDF pages: the base's confined helper that gives pixels
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T07:44Z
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
- 2026-12-23T07:28Z The desktop coordinator's bar is in: 100 ms for the first picture at the panel's own size, a 24-megapixel JPEG included.
  - Found, and it settles the shape of the request: a sealed memory file cannot be bound into a sandbox (bwrap: no such file), but works as its standard input. So the open file is the helper's standard input, never a bind.
  - The image has Python and libjpeg-turbo 3.2.1, whose decoder can give 1/2, 1/4 and 1/8 of the size directly. The x86_64 script needs no compiled program.
- 2026-12-23T07:35Z The interface is written: os/docs/picture-helper.md on base/picture-helper, 78437a227. Nothing of the program is built; it waits for the coordinator's answer.
  - The bar of 100 ms for a 24-megapixel JPEG at 1040 by 650 is missed through the picture library, which decodes a JPEG whole: 131 to 144 ms before any reduction.
  - libjpeg-turbo, in the image already, decodes it at a quarter of the size directly. Expected about 55 ms on the x86_64 machine: an estimate, not measured.
  - A progressive JPEG and an AVIF of that size probably miss the bar either way.
  - The x86_64 script for this is ready: display size and full size, the kinds (WebP, GIF, JPEG XL, TIFF and BMP added), PDF facts and pages, 40 thumbnails with 1 to 16 at once. Tried on another aarch64 Linux system, not on our image.
- 2026-12-23T07:38Z The interface is accepted by all its readers. Six points to settle with measurements before the program is built: scale 2 (1950 by 1300), the pipe, the start from a running Node process, held arrow keys, a picture opened among 40 thumbnails, and our own apps in a Flatpak.
- 2026-12-23T07:38Z Coordinator: measured on the lab PC (24 processors, idle), the sandbox's start included
  - 24-megapixel JPEG at 975x650: 92 ms with a reduced decode, 232 ms through the picture library; progressive 232 ms; 24-megapixel AVIF 261 ms
  - 40 thumbnails of 24-megapixel JPEGs: 716 ms with 4 at once; of 1200x800 JPEGs: 55 ms
  - All kinds asked for decode on x86_64 except HEIC
  - The interface is accepted by the desktop, the apps, Quick Look and Files. To settle before code: a display at scale 2, the pipe, the start from Node, arrow keys held, and how our own sandboxed apps reach the helper
- 2026-12-23T07:44Z A second measurement is written: a stand-in for the helper (JPEG alone) with its real sandbox and a tight filter that lets it start threads, driven from a running Node process of 200 MB. First trial on an aarch64 Linux system, not our image, few repeats:
  - The large size, 1950 by 1300, costs about 10 ms more than the display size; the reduction is 2 ms on four threads.
  - Ended helpers are gone in under a millisecond, 25 a second.
  - The Flatpak part is being tried in a container before the script goes to the test machine.
