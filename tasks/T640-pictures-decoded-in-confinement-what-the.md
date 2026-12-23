---
id: T640
title: Pictures decoded in confinement: what the image offers for thumbnails and previews
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T06:12Z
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
