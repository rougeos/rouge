---
id: T1693
title: Base: the next freedesktop-sdk 26.08 release
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T23:11Z
---

## Goal

The base moves to the next freedesktop-sdk 26.08 release, as soon as there is one after 26.08.6.

It brings small releases of systemd (261.6), the portal's front end (1.22.2, which repairs a standstill in handing files to apps) and others. It is a change of nearly every element, so it lands alone.

## Done when

- [ ] The pin is on the new tag; what changed in it is read, and named in the commit
- [ ] A full run on both architectures and the Mac variant are green; size, start-up time and the first build's length are written down
- [ ] Firmware updates (fwupd) are tried once with the new systemd, which closes more of the kernel's files to it
- [ ] The workarounds that it makes needless are taken out

## Log

- 2026-12-26T23:11Z At the next base release, compare its portal front end with ours (rouge/xdg-desktop-portal-files.bst, T1835): the element stays only for as long as T1701 needs it.
