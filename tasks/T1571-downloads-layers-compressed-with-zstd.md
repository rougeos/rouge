---
id: T1571
title: Downloads: layers compressed with zstd instead of gzip
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T00:24Z
parent: T322
---

## Goal

An update downloads its layers compressed with gzip. With zstd at level 9 the same layers are 17 % smaller: 1,343 MB instead of 1,617 MB for a whole x86_64 image, measured in T322. Pushing takes about as long as today, and unpacking is no slower.

Computers that hold the image already download nothing again when only the compression changes: seen with twelve layers in a test, and read in bootc's code.

It waits for the joint branch, since the updater's guess of the room it needs changes with it.

## Done when

- [ ] The published images' layers are zstd, on both architectures
- [ ] The updater asks for enough free room: its factor goes by the unpacked size, with a test
- [ ] A computer with a gzip image updates to a zstd one and fetches only the layers that changed: seen in the update tests
- [ ] GHCR and the runner's own tools take them, and a container can be built on the published image with Podman and Docker
