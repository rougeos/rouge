---
id: T2213
title: Desktop: what waits for a look on the image becomes a test of the image
status: in-progress
owner: t2213-image-looks
area: kit
created: 2026-12-27
updated: 2026-12-27T21:46Z
---

## Goal

Eleven of the desktop's tasks wait for somebody to look at the running image (T2202).

A look happens once; a line in the image's tests holds at every landing. The base system's coordinator asks for five of them as such lines, and for one pack for the times that need a real graphics card.

## Done when

- [ ] One pack for the test PC reads the four times of T1046, T590, T061 and T535 in a few minutes, writes one file and leaves the machine as it was
- [ ] Five looks are lines in the base's image tests, each seen red with something that breaks it: T2093, T661, T714, T361, T1016
- [ ] The tasks that waited for them are closed or say what was found

## Log

- 2026-12-27T21:45Z assigned: t2213-image-looks
- 2026-12-27T21:46Z started
