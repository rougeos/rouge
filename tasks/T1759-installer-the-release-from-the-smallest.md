---
id: T1759
title: Installer: the release, from the smallest disk to the published file
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T19:15Z
parent: T1558
---

## Goal

The installer becomes something a person can download and use: the last stage of its design (D428).

Until then everything runs on TEST keys and with a test's smallest disk of 24 GiB.

It waits for the stages before it (T1559, T1561, the start-up keys, the screens) and for real signing keys, which do not exist yet.

## Done when

- [ ] One smallest disk, held by the service and told to the screens as needed_bytes: a disk sold as 64 GB is accepted, a smaller one is refused (D428). The TEST image keeps its own number
- [ ] Tests have shown whether 64 GB is roomy enough, or the owner is asked about 128 GB before the release
- [ ] One stick holds the standard system and the one for Nvidia cards, and picks the right one
- [ ] The published file comes with its size, hash and signature in a form a program can read, and a finished stick can be checked (for the stick tool, T745)
- [ ] Tried on real hardware with a person beside it: firmware settings, keys, the whole way to the first sign-in
