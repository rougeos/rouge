---
id: T095
title: Smaller image: firmware without a driver, and locale files stored once
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T22:21Z
---

## Goal

From the first weekly performance review (T092; its evidence and scripts are under build/perf-review/, method in METHOD.md there). The product image is 4.86 GB uncompressed and 1.89 GB compressed. Two cuts were found that remove nothing anyone uses: (1) firmware whose driver our kernel does not build (on x86_64: Qualcomm chip folders 281 MB, Mellanox switch firmware 107 MB, Marvell switch firmware 72 MB; about 460 MB of the compressed image), and (2) compiled locale files stored many times over (1,018 MB in the layer for 233 MB of distinct content; about 180 MB of download, inferred). Make both, per architecture, in a way that stays right when the kernel's configuration changes: the firmware kept is derived from what the built modules and the built-in drivers ask for, not from a hand-written list, and a firmware file a built driver names is never removed.

## Done when

- [ ] Plan reviewed by the coordinator: how the kept firmware is derived on each architecture, where in the build it is cut without patching freedesktop-sdk, how identical locale files are stored once, and what each saves
- [ ] The cuts made on a branch; image and update sizes before and after from a run, on x86_64 and aarch64
- [ ] A check in every build that no built driver names a firmware file the image lacks
- [ ] The lab desktop starts, shows a picture and uses its network on the cut image

## Log

- 2026-12-17T22:21Z started
- 2026-12-17T22:21Z Started: worktree on branch base/image-diet from origin/main. Reading the build (system.bst lists fdsdk's linux-firmware directly; locales come from fdsdk locales.bst, localedef --no-archive) and pulling freedesktop-sdk's kernel artifacts for both architectures to measure what the modules declare.
