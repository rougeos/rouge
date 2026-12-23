---
id: T640
title: Pictures decoded in confinement: what the image offers for thumbnails and previews
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T07:07Z
---

## Goal

Files is starting on picture thumbnails (apps T524), and Quick Look and Preview will share the same rendering (D168). Decoding a picture a person did not make is where a decoder's fault becomes an attack, so the decoder must run confined.

Read on the lab PC from main's image, 2026-12-23: the image ships a library that decodes pictures in separate confined processes (libglycin-2, with loaders for JPEG, PNG, GIF, WebP, TIFF, HEIF, AVIF, JPEG XL and SVG) and the tool it confines them with (bwrap). But the command the image ships for thumbnails, glycin-thumbnailer, says itself 'running without sandbox' and never starts the confining tool: it is made to be confined by whoever calls it. It made a 64-pixel thumbnail in 35 ms.

Not read: whether the library's ordinary path (a program that links it) does confine its loaders on our image, for an account and from inside one of our app's units; what that confinement allows; aarch64.

This task finds that out and says what the base offers the framework for decoding a picture safely: the library as it is, a small helper of the base, or a rule for callers.

## Done when

- [ ] Shown on main's image, for an account: whether a program using the library gets its loaders confined, and what the confined process can reach (files, network, the session's bus)
- [ ] The same from inside an app's unit of ours, and on aarch64
- [ ] A written answer for the desktop and apps coordinators: what to call for a thumbnail or a preview, and what must never be called on a file a person did not make
- [ ] An image test holds it: a picture decoded the offered way cannot read a file of the account

## Log

- 2026-12-23T06:13Z started
- 2026-12-23T06:15Z Read the library's source at the version the junction builds (freedesktop-sdk 26.08.6: glycin 2.1.5, its crate glycin 3.1.0, sandbox.rs identical to the tag's).
  - The default selector (Auto) picks bwrap outside Flatpak, but first runs a probe: bwrap with the full argument list and seccomp filter on /usr/bin/true. It falls back to no sandbox, with only a line on stderr, when that probe dies of SIGSYS or bwrap prints a namespace-creation or uid-map error. Any other failure keeps bwrap (fails closed).
  - bwrap is found through PATH. glycin-thumbnailer forces NotSandboxed in its code, which explains the coordinator's reading.
  - Next: a client and a probe loader, then the aarch64 VM.
- 2026-12-23T06:17Z Coordinator: the apps coordinator reports, as relayed, that the owner picked Preview as the second app (apps T118; its viewing window is apps T643), so this task covers PDF pages beside pictures.
  - Read on the lab PC from main's image: for PDF the image holds Poppler (libpoppler, its GLib and C++ forms, and the commands pdftoppm and pdftocairo) and Ghostscript (gs). No PDFium, no MuPDF. Nothing confines them by itself.
  - To weigh in the answer: Poppler is under the GPL, and this repository's own code is MIT (D122): calling its command as a separate confined process is one thing, linking it into the framework another; which one the design needs is said in the answer, and a licence question goes to the owner
- 2026-12-23T06:22Z Resumed after the stop. State found: the VM's make still downloading the aarch64 TEST image of run 51251845661 (no VM running yet, no slot held by me), nothing of mine in the build machine yet. The PDF addition is taken: pictures first, then a page of a PDF.
- 2026-12-23T06:25Z Resumed after a second interruption. State found: the image download had been cut with the session (no VM, no slot of the heavy lock held); the client and the probe are built for aarch64 in the build machine. The download starts again.
- 2026-12-23T06:28Z One small program does both jobs: it calls the library the default way, and it stands in as a loader (a probe) to report what the confinement lets a loader reach. The check script is written; it also covers the units' restrictions, the costs and a page of a PDF.
  - Read in the source meanwhile: one loader process serves every picture of its kinds that a program opens, and stays 30 s after the last one. The library has no time limit on a decode.
  - Waiting on the image's download.
- 2026-12-23T06:31Z The image's download stalled at 1.4 GB (its connection open, no data for two minutes); stopped and started again. The x86_64 binary for the coordinator's check is built.
- 2026-12-23T06:33Z Coordinator: the apps coordinator relays (2026-12-23) that the owner put Quick Look before Preview. For this task: the answer serves Quick Look first, so it also gives the time from asking to pixels for one large picture and one PDF page, not only for many small thumbnails
- 2026-12-23T06:33Z Taken from the coordinator: Quick Look is the first user of the answer. Added: the time from the request to pixels for one 24-megapixel JPEG, one HEIC and one PDF page, first and later calls apart, with the share that is starting the confined process; and a line on whether one interface serves one large picture and many thumbnails.
- 2026-12-23T06:38Z The image is downloaded and is being installed. Read in the junction meanwhile: libheif is built without the HEVC decoder (libde265 off), so of the HEIF family only AVIF should decode; to be confirmed on the image.
- 2026-12-23T06:51Z The disk is being written (sealed and signed); the VM starts by itself when it is ready.
- 2026-12-23T07:03Z The VM is up (main's run 51251845661, aarch64). Running the checks.
- 2026-12-23T07:06Z First results on aarch64 (main's run 51251845661), as an account through its own service manager:
  - The library's ordinary path does confine: bwrap is started twice (an availability test on /usr/bin/true, then the loader), all seven namespaces are the loader's own, a system-call filter is on, no capability, no new privileges.
  - Files' unit as it is today carries no restriction, and the loader is confined in it.
  - A unit with RestrictNamespaces=yes, or with SystemCallFilter=@system-service at its default action, makes the library decode with NO confinement: the picture loads, and one line on stderr is the only sign. With the selector set to bwrap the same unit gets an error instead.
  - HEIC (HEVC) does not decode on the image; AVIF does.
  - Next: what the confined loader reaches (the probe's report was lost to a race, being fixed), then the timings on a quieter machine.
- 2026-12-23T07:07Z The Mac is overloaded: the VM is stopped as soon as the checks without timing are done (the probe's report, the page filter). Every time measured here is marked unreliable; the timing goes in the script for the x86_64 machine.
