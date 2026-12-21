---
id: T322
title: Image size: cuts that lose nothing
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T10:07Z
---

## Goal

The image is smaller where nothing is lost, from the weekly review (T259). The x86_64 product image is 3.56 GB unpacked, 1.31 GB compressed.

Cuts that need no product choice, with their measured size unpacked:
- Mesa's OpenCL stack (libclang-cpp, Rusticl, libclc, SPIR-V, clang headers): about 195 MB, removed through an element of ours and only after checking nothing else links it
- podman-remote 39.8, ghostscript's PCL and XPS interpreters 49.5, xgettext 13.8, bootc's integration tests 5.6, system-reinstall-bootc 3.3 MB
- an older set of Nvidia firmware for the open driver (42 MB), if the driver asks only for the newer
- udisks2 started when asked for, not at every start (1.26 s of start-up work, 20 MB resident on the lab machine)
- the system bus's configuration names a group that does not exist ('netdev'), logged at every start

Needs the owner's word, not asked yet (not urgent: 2.2 GB for the installer 'isn't too bad'): dictionaries for 64 languages (460 MB; en_US alone is 22), Qualcomm firmware in every arm64 image and 61 MB of it in every arm64 boot image (are Snapdragon laptops a target?), locales and translations (412 MB, with T172).

## Done when

- [ ] Each cut made with its size before and after, compressed, in the lint job's table The lint job fails when one of the removed things comes back The three choices put to the owner when image size next matters
