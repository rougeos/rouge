---
id: T095
title: Smaller image: firmware without a driver, and locale files stored once
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T00:58Z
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
- 2026-12-17T22:49Z Plan. Firmware: a new element rouge/firmware.bst (kind script) stands in system.bst for fdsdk's linux-firmware, which stays unchanged and keeps its cache key; it stages linux-firmware and the image's kernel (ours or fdsdk's, by the kernel option) at their own locations and runs os/files/oci/firmware.py keep. Kept, derived per architecture from the kernel as built: every name the modules declare (modinfo firmware=) and built-in drivers declare (modules.builtin.modinfo), wildcards and .zst forms included; every firmware path the drivers' code names without declaring it (strings of every module and of vmlinux from our kernel's relink kit: catches iwlwifi's older API files, SOF topologies, ath11k board dirs, nvidia/%s GSP, cirrus/%s amps); judged by directory group two levels deep (intel/iwlwifi, qcom/sm8250), top-level files always kept, link targets of kept links kept, amd-ucode always kept (built-in loader). A declared-only rule would have dropped iwlwifi (119 MB) and SOF: measured on main's images. Expected (measured on run 50008435163's images): x86_64 removes 489 of 1,050 MB (mellanox 107, mrvl/prestera 75, qcom SoC dirs, dpaa2, cxgb4...), aarch64 256 MB (mellanox, prestera, Intel SOF, i915). Check: every image element runs firmware.py check on its root: every declared name that linux-firmware has must resolve in the image, and no firmware link may dangle; fails the build. Locales: 1,018 MB apparent for 233 MB unique because BuildStream artifacts keep no hard links; the image script hard-links identical locale files (same bytes, mode, owner, time, xattrs) before build-oci; build-oci writes tar link entries, layerkeep keeps links with their target, composefs keeps one inode. Expected about 785 MB off the uncompressed image. Risks: an undeclared runtime name built from fragments the string scan misses (report lists removed groups for review); first update after this downloads the new firmware and locale layers.
- 2026-12-17T23:11Z Committed the cuts on base/image-diet (not pushed yet): rouge/firmware.bst, os/files/oci/firmware.py (keep and check), os/files/oci/link-identical.py, image elements run the check and link the locales. Tested firmware.py on a synthetic tree (declared, glob, strings, link targets, check failing on a missing declared file and on a dangling link) and link-identical in the build machine; bst show loads on both architectures. Waiting to push until main's run 50174420668 has saved the freedesktop-sdk artifacts (coordinator's request), so the branch run restores them.
- 2026-12-18T00:09Z Pushed base/image-diet (commit 2f3fc9f) at 00:09 UTC, after main's run 50174420668 saved its freedesktop-sdk artifacts; base run 50189623306 started.
- 2026-12-18T00:58Z Run 50189623306, x86_64 image job green. Product image 4,860 -> 3,583 MB uncompressed, 1,895 -> 1,326 MB zstd (main run 50174420668 for before), 94 -> 92 layers. Firmware: 489 MB of linux-firmware's 992 MB removed (116 groups: mellanox 107, mrvl/prestera 75, qcom SoC dirs, dpaa2, cxgb4, netronome...), vmlinux of our kernel scanned. Check passed in all three images (2,261 declared names, 1,856 in linux-firmware, 0 problems). Locales: 3,214 of 6,000 files made hard links, 786 MB stored once. The run built 71 freedesktop-sdk elements from source (the cache lookup fixed later on main). Waiting for aarch64 and the tests.
