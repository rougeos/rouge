---
id: T052
title: Nvidia product image, built and released with the base
status: in-progress
owner: nvidia agent
area: os
created: 2026-12-17
updated: 2026-12-17T08:06Z
---

## Goal

Build the separate Nvidia product image of D142: the base's elements plus Nvidia's, built from the same commit in the same run, sealed and signed on its own, published only together with the base. Starts after the branch is merged; the agent's plan comes with its stage 1 report.

## Done when

- [ ] Plan reviewed by the coordinator
- [x] Both images built, sealed and tested in one run
- [ ] Merged to main

## Log

- 2026-12-17T05:08Z started
- 2026-12-17T05:08Z Plan. The image is called rouge-nvidia: x86_64 with our kernel, in the same run and from the same commit as the base. It is the product image's elements plus Nvidia's: the open kernel modules built against our kernel, the GSP firmware, nvidia-smi and its library, Nvidia's licence beside them, and a new small settings element (nouveau off, Nvidia's modules loaded for the card, kernel modesetting on). The lab's test image will take the same settings element, so the lab and the product cannot drift apart. Nvidia's GL, EGL, Vulkan and GBM libraries are not added yet: the image has no graphical session to use them.
- 2026-12-17T05:08Z Plan, CI. The image job builds rouge-nvidia beside the two images it already builds, checks it like the product image (lint, no test-only files, the D157 checks) plus Nvidia's files with the licence beside them, and ships it in the same artifact. The integrity job seals it with the product's throwaway keys (the digest check is part of sealing), checks that the Nvidia modules are signed, installs it on a disk and boots it under Secure Boot in the emulator, which has no Nvidia card: it must reach a login prompt with nothing of Nvidia loaded. Either image failing fails the run, so the two are only ever good together. Not in this step: a switch test between the two images, and publishing to a registry, which the base image does not have yet either.
- 2026-12-17T05:08Z Plan, cost. Nothing new is built twice: the Nvidia elements are already built and cached for the lab image. New per run: one more image assembly and layer cut (a few minutes), its export and checks, then a sealing, an install and one boot in the integrity job. My estimate is 15 to 20 minutes more on the x86_64 path, to be measured. Actions cache: only the tiny settings element is added to the existing own-element entry; images are not cached. The run's workflow artifact grows by the compressed image, about 2.4 GB, kept 5 days; that is artifact storage, not the Actions cache.
- 2026-12-17T05:11Z Pushed the first version on branch base/nvidia-image. It adds the elements of the image rouge-nvidia, builds it in the image job beside the base, and in the integrity job seals it on its own, checks that its Nvidia modules are signed, and boots it under Secure Boot in the emulator. The lab's test image now takes the same Nvidia stack and settings file as rouge-nvidia. CI run 49981585506 is building.
- 2026-12-17T05:15Z Following the coordinator's notes: a hand rerun of the integrity tests against an older build without the Nvidia image now records 'no Nvidia image in this base run' instead of failing. A run started by the build itself still requires the image. Per D160, the settings file says that older Nvidia cards run the base image with nouveau. Committed, not pushed yet: pushing now would cancel the run in progress. I am also keeping my integrity changes small and self-contained, because another task is reworking the same files.
- 2026-12-17T05:20Z First run failed in a few minutes: the new settings element lacked one line, a setting that the lab's element had. Fixed and pushed together with the earlier commit (hand reruns, D160 comment). New CI run started.
- 2026-12-17T05:20Z Plan change from the coordinator: the branch keeps its own name in the build triggers, and the coordinator takes it out at the merge. I report as soon as a run is green on the code; spec-only commits after that need no new run.
- 2026-12-17T06:14Z Scope change from the coordinator (owner, for the graphics tests of T069): rouge-nvidia will also carry Nvidia's graphics user-space. That means EGL and OpenGL ES with the glvnd vendor file, the GBM backend, and the Vulkan driver with its ICD file, all unmodified and with the licence beside them. It goes in a following commit with a run of its own, after the current run reports.
- 2026-12-17T06:16Z Graphics files chosen from Nvidia's package manifest, about 250 MB. EGL and OpenGL ES go through freedesktop-sdk's glvnd: Nvidia's vendor libraries and EGL vendor file, not its own copies of libEGL and libGLES. Also the GBM backend, the EGL platforms for GBM and Wayland, and the Vulkan driver with its ICD file. Nvidia's Vulkan driver lives in its GLX library, which also needs X11 client libraries that the image already has. Prepared locally with a new check that every Nvidia graphics library finds what it needs in the image; to be pushed once the current run ends.
- 2026-12-17T06:40Z Image job passed with rouge-nvidia (run 49982847813). The image is 5.00 GB uncompressed against 4.86 GB for the base, in 96 layers against 94; nothing shares a layer for lack of budget. Compressed it is a 1.97 GB artifact, kept 5 days. Nvidia's licence is beside its files, and it enables exactly the same units as the base. The Actions cache is unchanged at 386 MB for our elements (the same as main), because the Nvidia elements were already cached. The x86_64 image job took about 4 minutes longer than main's, which is within run-to-run noise. Waiting for the aarch64 image and then the tests.
- 2026-12-17T08:06Z Run 49982847813 is green on commit 8a1c5d7: both images, integrity, updates and accounts. rouge-nvidia was sealed on its own with 2,179 modules signed (the base has 2,175, plus Nvidia's four, each signature checked) and its own digest. It booted under Secure Boot in the emulator to a login prompt, with no automatic login and no line from Nvidia's modules (test PN). Sealing took about 2 minutes, the install about 2.5, the boot test about 2. Spec 28 section 8.10 describes the image as built and measured.
- 2026-12-17T08:06Z checked: Both images built, sealed and tested in one run
