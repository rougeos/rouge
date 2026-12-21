---
id: T052
title: Nvidia product image, built and released with the base
status: done
owner: nvidia agent
area: os
created: 2026-12-17
updated: 2026-12-17T23:10Z
---

## Goal

Build the separate Nvidia product image of D142: the base's elements plus Nvidia's, built from the same commit in the same run, sealed and signed on its own, published only together with the base.

Starts after the branch is merged; the agent's plan comes with its stage 1 report.

## Done when

- [x] Plan reviewed by the coordinator
- [x] Both images built, sealed and tested in one run
- [x] Merged to main

## Log

- 2026-12-17T05:08Z started
- 2026-12-17T05:08Z Plan. The image is called rouge-nvidia: x86_64 with our kernel, in the same run and from the same commit as the base.
  - It is the product image's elements plus Nvidia's: the open kernel modules built against our kernel, the GSP firmware, nvidia-smi and its library, Nvidia's licence beside them, and a new small settings element (nouveau off, Nvidia's modules loaded for the card, kernel modesetting on).
  - The lab's test image will take the same settings element, so the lab and the product cannot drift apart.
  - Nvidia's GL, EGL, Vulkan and GBM libraries are not added yet: the image has no graphical session to use them.
- 2026-12-17T05:08Z Plan, CI. The image job builds rouge-nvidia beside the two images it already builds, checks it like the product image (lint, no test-only files, the D157 checks) plus Nvidia's files with the licence beside them, and ships it in the same artifact.
  - The integrity job seals it with the product's throwaway keys (the digest check is part of sealing), checks that the Nvidia modules are signed, installs it on a disk and boots it under Secure Boot in the emulator, which has no Nvidia card: it must reach a login prompt with nothing of Nvidia loaded.
  - Either image failing fails the run, so the two are only ever good together.
  - Not in this step: a switch test between the two images, and publishing to a registry, which the base image does not have yet either.
- 2026-12-17T05:08Z Plan, cost. Nothing new is built twice: the Nvidia elements are already built and cached for the lab image.
  - New per run: one more image assembly and layer cut (a few minutes), its export and checks, then a sealing, an install and one boot in the integrity job.
  - My estimate is 15 to 20 minutes more on the x86_64 path, to be measured. Actions cache: only the tiny settings element is added to the existing own-element entry; images are not cached.
  - The run's workflow artifact grows by the compressed image, about 2.4 GB, kept 5 days; that is artifact storage, not the Actions cache.
- 2026-12-17T05:11Z Pushed the first version on branch base/nvidia-image.
  - It adds the elements of the image rouge-nvidia, builds it in the image job beside the base, and in the integrity job seals it on its own, checks that its Nvidia modules are signed, and boots it under Secure Boot in the emulator.
  - The lab's test image now takes the same Nvidia stack and settings file as rouge-nvidia. CI run 49981585506 is building.
- 2026-12-17T05:15Z Following the coordinator's notes: a hand rerun of the integrity tests against an older build without the Nvidia image now records 'no Nvidia image in this base run' instead of failing.
  - A run started by the build itself still requires the image. Per D160, the settings file says that older Nvidia cards run the base image with nouveau.
  - Committed, not pushed yet: pushing now would cancel the run in progress. I am also keeping my integrity changes small and self-contained, because another task is reworking the same files.
- 2026-12-17T05:20Z First run failed in a few minutes: the new settings element lacked one line, a setting that the lab's element had. Fixed and pushed together with the earlier commit (hand reruns, D160 comment).
  - New CI run started.
- 2026-12-17T05:20Z Plan change from the coordinator: the branch keeps its own name in the build triggers, and the coordinator takes it out at the merge.
  - I report as soon as a run is green on the code; spec-only commits after that need no new run.
- 2026-12-17T06:14Z Scope change from the coordinator (owner, for the graphics tests of T069): rouge-nvidia will also carry Nvidia's graphics user-space.
  - That means EGL and OpenGL ES with the glvnd vendor file, the GBM backend, and the Vulkan driver with its ICD file, all unmodified and with the licence beside them.
  - It goes in a following commit with a run of its own, after the current run reports.
- 2026-12-17T06:16Z Graphics files chosen from Nvidia's package manifest, about 250 MB.
  - EGL and OpenGL ES go through freedesktop-sdk's glvnd: Nvidia's vendor libraries and EGL vendor file, not its own copies of libEGL and libGLES.
  - Also the GBM backend, the EGL platforms for GBM and Wayland, and the Vulkan driver with its ICD file.
  - Nvidia's Vulkan driver lives in its GLX library, which also needs X11 client libraries that the image already has.
  - Prepared locally with a new check that every Nvidia graphics library finds what it needs in the image; to be pushed once the current run ends.
- 2026-12-17T06:40Z Image job passed with rouge-nvidia (run 49982847813). The image is 5.00 GB uncompressed against 4.86 GB for the base, in 96 layers against 94; nothing shares a layer for lack of budget.
  - Compressed it is a 1.97 GB artifact, kept 5 days. Nvidia's licence is beside its files, and it enables exactly the same units as the base.
  - The Actions cache is unchanged at 386 MB for our elements (the same as main), because the Nvidia elements were already cached.
  - The x86_64 image job took about 4 minutes longer than main's, which is within run-to-run noise. Waiting for the aarch64 image and then the tests.
- 2026-12-17T08:06Z Run 49982847813 is green on commit 8a1c5d7: both images, integrity, updates and accounts. rouge-nvidia was sealed on its own with 2,179 modules signed (the base has 2,175, plus Nvidia's four, each signature checked) and its own digest.
  - It booted under Secure Boot in the emulator to a login prompt, with no automatic login and no line from Nvidia's modules (test PN).
  - Sealing took about 2 minutes, the install about 2.5, the boot test about 2. Spec 28 section 8.10 describes the image as built and measured.
- 2026-12-17T08:06Z checked: Both images built, sealed and tested in one run
- 2026-12-17T08:06Z Pushed Nvidia's graphics user-space; run 50006762274. Files added, unmodified, under /usr/lib/x86_64-linux-gnu: libEGL_nvidia, libGLESv2_nvidia and libGLESv1_CM_nvidia, with their soname links;
  - libGLX_nvidia, which holds the Vulkan driver; libnvidia-eglcore, -glcore, -glsi, -gpucomp, -tls, -glvkspirv, -rtcore and -allocator;
  - libnvidia-egl-gbm, -egl-wayland and -egl-wayland2.
  - In the GL/default tree that freedesktop-sdk's loaders reach through its GL links: the EGL vendor file 10_nvidia.json (share/glvnd/egl_vendor.d), the Vulkan ICD nvidia_icd.json (lib/vulkan/icd.d), and the GBM backend nvidia-drm_gbm.so, a link to libnvidia-allocator (lib/gbm).
  - EGL platform files for GBM and Wayland go in /usr/share/egl/egl_external_platform.d, and Nvidia's application profiles in /usr/share/nvidia.
  - Left out: Nvidia's own libEGL, libGLES and libGL, the GLX vendor setup, the X driver, the X11 EGL platforms, CUDA, OpenCL, video, and the Vulkan layers file. nvidia-drm modesetting is unchanged.
- 2026-12-17T08:18Z Main changed under the branch: the tests now run in parallel groups. Merged main locally and adapted.
  - Test PN joins the boot group and is only run where the Nvidia image is prepared (SL3 moved to another group to even them out). rouge-nvidia's download, sealing and install happen only in the group that needs them.
  - The group plan checks locally. To be pushed once graphics run 50006762274 has finished; I am waiting on that run.
- 2026-12-17T08:18Z Pushed the merge with main (commit ba679d9), on the coordinator's word. It includes the graphics user-space.
  - Run 50008734820 replaces run 50006762274, which was cancelled while still in its image jobs.
- 2026-12-17T12:40Z Run 50008734820 (merge with main plus the graphics user-space) is green: both images, the three integrity groups with PN in boot, updates, accounts.
  - Every Nvidia graphics library resolves inside rouge-nvidia and the TEST image;
  - the vendor files are in place for glvnd EGL, GBM and Vulkan. rouge-nvidia is 5,255 MB uncompressed and 2,055 MB compressed, with 99 layers and none sharing a bin;
  - rouge is unchanged. Modules signed: 2175 for rouge, 2179 for rouge-nvidia, all four Nvidia modules carry a signature. The boot group took 2,377 s against 1,957 s on main.
  - Found while measuring: a failed run had saved an empty kernel cache entry (202 bytes) for this branch, so the branch's runs rebuilt the kernel, about an hour each.
  - A known cost of the cache-save rule, not of rouge-nvidia; main is not affected. Spec 28 updated with the files, where they went and the figures (spec-only commit, no run).
  - Ready for review.
- 2026-12-17T21:35Z checked: Plan reviewed by the coordinator
- 2026-12-17T21:35Z checked: Merged to main
- 2026-12-17T21:35Z Merged to main as defdfe5 by the coordinator, after reading the diff and the branch's green run on the new test layout (run 50008734820):
  - rouge 2,175 and rouge-nvidia 2,179 signed modules, PN boots to a login prompt under Secure Boot with no line from Nvidia's modules, every Nvidia graphics library finds what it needs in both images.
  - Found while reading that run: its x86_64 image job took 105 minutes because it built the kernel again (62 minutes) although nothing of the kernel had changed.
  - Cause: an earlier cancelled run on the branch had saved an empty kernel cache entry (202 bytes) under the right key, and a branch's own entry is restored before main's.
  - The entry is deleted, and the build no longer saves an empty entry (same merge)
- 2026-12-17T23:10Z Main's run on the merge (50163240781, defdfe5) is green in every job: both images, the lab image, integrity (boot with P0 and PN, tamper-1, tamper-2), accounts, updates.
  - The same Nvidia elements, in the lab image built from the graphics branch, drove the lab desktop's screen through Nvidia's GBM, EGL and Vulkan files (spec 28 section 10.7)
- 2026-12-17T23:10Z done
