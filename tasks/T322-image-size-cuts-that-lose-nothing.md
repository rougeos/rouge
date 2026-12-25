---
id: T322
title: Image size: cuts that lose nothing
status: in-progress
owner: t322-smaller
area: os
created: 2026-12-21
updated: 2026-12-25T23:15Z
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

## Log

- 2026-12-21T11:39Z Coordinator: the published aarch64 installer disk went from 1,873,515,221 to 1,893,981,175 bytes (+20.5 MB) between main's runs of 6d69538f and 847f901f, while the x86_64 one grew by 40 KB for the same change (the Flatpak patch). So the aarch64 disk's compressed size moves by tens of megabytes for reasons other than content: to look at when this task starts (how the disk is filled and whether its free space is written as zeros). Room left under the job's 1.9 GiB limit: 146 MB
- 2026-12-25T23:14Z assigned: t322-smaller
- 2026-12-25T23:14Z Started now: the critical path waits for outside readings, and the installer copies this image, so each megabyte is time at every install and update.
  - First: each cut measured again on today's image, with what links or calls the thing removed.
  - Then the cuts that lose nothing, on a branch, with a check that keeps them out.
  - The three choices for the owner (dictionaries, firmware for ARM laptops, translations) stay out of it.
- 2026-12-25T23:15Z started
- 2026-12-25T23:15Z Stage 1 started: measuring on today's images from CI's last main run, nothing built on the Mac.
