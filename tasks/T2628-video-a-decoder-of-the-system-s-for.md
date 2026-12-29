---
id: T2628
title: Video: a decoder of the system's for computers without a video chip
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T15:38Z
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

## Log

- 2026-12-29T15:35Z From the player (T2627): this decoder also takes sound in AAC.
  - Most phones and cameras record H.264 or H.265 with AAC. The runtime can decode AAC, but its plugin loads the GPL build of FFmpeg into the app where the extra codecs are installed, which D479 rules out.
  - Until it is there, the player tells such a file as unsupported, also on a computer whose chip decodes the picture. So this decoder is needed on every computer, not only on those without a chip.
- 2026-12-29T15:37Z From Kit (the player, T2627): the system's decoder is to take AAC sound as well, on every computer, so that phone videos play without the GPL decoder being loaded into an app.
- 2026-12-29T15:37Z started
- 2026-12-29T15:38Z Design page: reading done; measuring the cost of passing pictures between two processes in a throwaway trial
