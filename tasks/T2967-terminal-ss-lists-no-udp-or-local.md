---
id: T2967
title: Terminal: ss lists no UDP or local sockets on the new base
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T16:38Z
parent: T1693
---

## Goal

From the new base system on, `ss -u` and `ss -x` in Terminal say that the kernel lacks support and list nothing. The newer `ss` no longer reads the older source it fell back on.

A developer looking for what holds a port expects these to work. The kernel's options for it are off in both of our kernels; TCP is listed as before.

## Done when

- [ ] `ss -Hlnup` and `ss -x` list sockets on an image, on both processors
- [ ] What a program inside a sandbox may ask the kernel this way is looked at before it is turned on

## Log

- 2026-12-31T16:38Z Goes in with the next change to the kernel: a build of both kernels for this alone is not worth it, and TCP is listed as before. The lines sit beside INET_DIAG in both kernels' configurations.
