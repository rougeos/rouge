---
id: T1313
title: mac-vm: our packaged apps on arm64, with the app repository's disk
status: in-progress
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T07:32Z
parent: T1312
---

## Goal

The arm64 test machine on the Mac (mac-vm test) can run the tests of our apps' delivery, DL1 to DL5.

They need the app repository of the same build on a disk of its own. The x86_64 job makes that disk from app-repo-x86_64; the Mac's tool has no such step for app-repo-aarch64, so nobody has ever installed or opened one of our packaged apps on arm64.

Apps does the run (T1312).

## Done when

- [ ] One command takes a run's number, fetches its arm64 image and app repository, and runs DL1 to DL5 in a machine that is thrown away
- [ ] It says which commit the image and the tests are of, and refuses an image and a repository of two different runs
- [ ] Run once by the agent up to DL1; the command and the run's number are given to Apps

## Log

- 2026-12-24T07:32Z started
