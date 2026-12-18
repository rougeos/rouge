---
id: T210
title: The desktop on our OS: a quick loop for trying a build, then the desktop as an image element
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T22:41Z
---

## Goal

Brick 3 of the plan (specs/os-plan.md), with the desktop coordinator. Two things: (a) a quick way to put a build of the desktop onto a running machine or VM of ours and start it as the session's compositor, without building an image (a build takes 45 minutes; the image is read-only, so where such a build lives and how it is started is to be designed: the user's folder, or a system extension); (b) the desktop as BuildStream elements in the image (kit's T074 holds the desktop's side: what it needs from the image, its first element). The OS side of (b): the libraries the list finds missing, and building the renderer inside the build (one compile takes about 14 GB of memory, against 16 GB on a standard runner: to measure before it is promised).

## Done when

- [ ] A documented command puts a desktop build on a running TEST machine and starts it as the session's compositor (brick 1)
- [ ] The gaps kit's T074 finds in the image are closed or are tasks
- [ ] The desktop's first element builds in CI on both architectures and its compositor starts in the user's session in a VM test
