---
id: T2078
title: Video: a translator of our own between apps and a Mac's decoder
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T14:01Z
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
