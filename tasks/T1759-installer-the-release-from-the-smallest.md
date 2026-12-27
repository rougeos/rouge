---
id: T1759
title: Installer: the release, from the smallest disk to the published file
status: in-progress
owner: t1876-into
area: os
created: 2026-12-26
updated: 2026-12-27T07:19Z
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

## Log

- 2026-12-27T07:18Z assigned: t1876-into
- 2026-12-27T07:18Z The first three items can start now: the stages before them are in the tenth joint branch, and none of them needs a real signing key. A design of one page first.
  - The published file and the trial on real hardware still wait: for the keys, and for a person beside the machine.
- 2026-12-27T07:19Z started
- 2026-12-27T07:19Z Reading the decisions and measuring what the two system images share, for a design of one page.
