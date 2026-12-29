---
id: T2628
title: Video: a decoder of the system's for computers without a video chip
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T14:39Z
parent: T1749
---

## Goal

A computer without a video chip, or a virtual machine, plays H.264 and H.265 too (the owner's decision D479).

The decoders belong to the system and run as a program of their own: an app hands over compressed video and gets pictures back. No GPL code is loaded into the app.

It begins with a page: how an app reaches it, what one app can use up, how the program is shut in, and what it costs to pass pictures between two processes, measured. The framework's player (T2627) is its first user and does not wait for it.

## Done when

- [ ] The page is written and the way is agreed with the kit coordinator
- [ ] The program decodes H.264 and H.265 for the framework's player on a machine without a video chip
- [ ] It has no access to files or the network, and one app cannot stop another's video
- [ ] Both outside reviews are read before it lands
