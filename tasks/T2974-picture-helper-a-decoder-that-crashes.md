---
id: T2974
title: Picture helper: a decoder that crashes leaves no entry either
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T20:47Z
---

## Goal

When the program that decodes a picture crashes, no file of its memory is kept, but the system's crash handler may still write one entry with the hour. The programs around it already leave none.

The decoders should be closed to the crash handler in the same way, in the sandbox and in an app's Flatpak, with no picture lost.

## Done when

- [ ] A decoder that is made to crash leaves no entry with the crash handler, on an image, beside a control that the handler hears
- [ ] All kinds of pictures and PDF pages still open, in the system and inside a Flatpak app

## Log

- 2026-12-31T20:47Z Found on the test PC: a program that crashes also leaves one line of the kernel's own record in the journal, with the hour, the program's name and the signal, and no word of the picture. Closing the decoders to the crash handler does not take that line away, so "no entry" here means the handler's; the kernel's line is told on the service's page.
