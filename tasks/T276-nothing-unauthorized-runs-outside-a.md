---
id: T276
title: Nothing unauthorized runs outside a sandbox: measure, then propose
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T02:34Z
---

## Goal

Make sure no unauthorized program can run outside a sandbox (the owner, 2026-12-21, with D183: 'We will need to ensure that no unauthorized programs can run unsandboxed though. Maybe only allow signed programs outside of the flatpak/podman sandboxes or something?').

D183 makes every unsandboxed program of a person equal to the person, so what may run unsandboxed is now where the security of services rests.

First a measurement, then a proposal for the owner (Q170).

## Done when

- [ ] Measured on our image, as a signed-in person:
  - every place a file can be written and then executed (the person's folder, /tmp, /run, /dev/shm, the runtime folder),
  - and every way to run code without executing a new file (the image's shells and interpreters on a script, a library preloaded, and the four planted configurations T255 found: a D-Bus activation file, a PipeWire configuration, a unit drop-in, a per-user Flatpak override)
- [ ] Read and tried: what the kernel offers to allow execution only from the verified image (an execution policy bound to fs-verity or dm-verity, mounts without the right to execute), whether our kernel is built for it, and what each breaks (developers, containers, Flatpak, the dev image)
- [ ] A proposal with options put to the owner: what 'authorized' means (in the signed image; signed by us; signed by anyone we list), how a developer still builds and runs code (in a container), and what is closed first
