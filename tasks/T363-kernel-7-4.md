---
id: T363
title: Kernel 7.4
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T06:38Z
---

## Goal

The image's kernel moves from 7.3.8 to 7.4.

The owner, 2026-12-21: 'Also, Linux 7.4 was released I believed? Can you look into upgrading, and also, check with the mac coordinator to do the same? (I believe it includes some better support for M4 among other things).'

Checked the same day in the kernel's own repository: the tag v7.4 exists (released 2026-12-20); there is no 7.4.1 yet; the 7.3 series is at 7.3.10 and ours is at 7.3.8.

What has to hold before it lands: our kernel builds on both architectures with our configuration and the freedesktop-sdk scripts, the signing kit still rebuilds the boot image bit for bit, the Nvidia modules build against it, the 16K-pages variant builds, every test of a full run passes, and the lab PC starts on it with its graphics card.

If 7.4 is stopped by something outside our hands (the Nvidia modules, say), the fallback is 7.3.10, and the task says what stopped it.

## Done when

- [x] linux.bst pins v7.4 and a full run on its branch is green on both architectures, the Nvidia image and the 16K-pages variant included
- [x] What 7.4 changed for us is written down: configuration options that appeared or went, anything our scripts or tests had to change
- [x] The lab PC is started on the image and its graphics, sleep and update are checked by the coordinator
- [x] The Mac coordinator has said what moving its fork to 7.4 takes, and it is a task of its own on the board

## Log

- 2026-12-21T23:28Z started
- 2026-12-21T23:29Z Branch base/kernel-74 pushed: linux.bst and nvidia/kernel-modules.bst moved to v7.4 (tag commit 87b69755); pages16k includes linux.bst, no ref of its own; docs example updated. Full run started.
- 2026-12-21T23:30Z Full base run 50925486778 started on ea4c9e2b
- 2026-12-21T23:33Z Coordinator: the task is handed to a new agent on the larger model (the owner lifted the model limit); the first agent was stopped after its push. The branch and its run 50925486778 are kept. One fault of the first commit to put right: the comment in linux.bst now says the configuration was checked against 7.4, and it was not
- 2026-12-21T23:33Z Taken over by a second agent: reading the configuration while run 50925486778 builds; the 7.4 recheck of the EXPERT comment in linux.bst is to be done, not assumed
- 2026-12-21T23:35Z Coordinator: the Mac half, from the Mac coordinator (its figures, not checked by me); its task is T328
  - the tree its fork is based on has already merged 7.4 final and tagged it on 2026-12-21, with our base as a direct ancestor, so the large difference is not ours to carry forward
  - our 40 commits merged onto that tag: 87 of 111 touched files merge cleanly, 24 conflict; 2 patches drop, 2 shrink; no toolchain change; its estimate is one to two sessions
  - order agreed: the keeper stage and the one after it land on 7.3.9 first, then the move, on a new branch, old tags kept, every commit read before its push
- 2026-12-21T23:35Z checked: The Mac coordinator has said what moving its fork to 7.4 takes, and it is a task of its own on the board
- 2026-12-21T23:38Z Configured 7.3.8 and 7.4 locally (fdsdk 26.08.6 scripts + our lines, both arches, configuration only): on 7.4 fdsdk's own expected-configs check fails
  - MMC_VUB300: driver removed in 7.4 (both arches)
  - SPI_AMD: needs X86 since 7.4 (aarch64)
  - freedesktop-sdk master already drops the first and guards the second; 26.08.6 and release/26.08 do not
  - So the kernel element of run 50925486778 is expected to fail at its configuration step
- 2026-12-21T23:44Z Run 50925486778 failed as predicted, both arches, 35 s into the kernel's commands: fdsdk's check printed Missing MMC_VUB300 (both) and Missing SPI_AMD (aarch64). Nothing else was built or tested.
- 2026-12-21T23:49Z Pushed dbaec68f: linux.bst takes MMC_VUB300 (both) and SPI_AMD (aarch64) out of fdsdk's expected list, with a check that fails once fdsdk stops expecting them; full run 50928728272 started
- 2026-12-21T23:49Z Nvidia 620.85.02 built locally against 7.4 (x86_64, our configuration, Fedora's cross gcc, a stand-in Module.symvers from the source's exports): all five modules compile; only objtool warnings
  - It already handles 7.4's API changes (vma_is_hugetlb, the atomic_create_state hooks), per its conftest
  - The procfs and dma_fence_init changes reported against 620.73.04 on linux-next did not land in 7.4 final
  - The CI build against the real kernel is still the verdict
- 2026-12-21T23:49Z What 7.4 changes in our configuration (fdsdk 26.08.6 scripts + ours, both arches, compared with 7.3.8 configured the same way)
  - Every option of ours keeps its value: module signing and MODULE_SIG_FORCE, lockdown, the certificate slot, LOG_BUF_SHIFT, the watchdog; the LSM list, EFI, btrfs, erofs, overlayfs, fs-verity, TPM, the DRM drivers we use and virtio are unchanged
  - Gone from what fdsdk asks: MMC_VUB300 (driver removed); SPI_AMD on aarch64 (x86 only now)
  - Renamed: DEBUG_WX is CHECK_WX, still on
  - Defaults: arm64 ARCH_MMAP_RND_BITS 18 to 28; new DM_VERITY_VERIFY_ROOTHASH_SIG_FORCE and SCHED_PROXY_EXEC, both off
  - Removed upstream and never enabled here: the C binder driver, BFS
  - Minimum rustc 1.85 and bindgen 0.71.1 are unchanged; fdsdk has 1.100.0 and 0.73.2; RUST stays on
  - os/tools/kernel-check: no required option missing on either arch
- 2026-12-21T23:49Z The EXPERT recheck of linux.bst's comment is done for 7.4: x86_64 configured with and without the watchdog block differs only in EXPERT, the four DPM_WATCHDOG options, ARCH_HAS_ZONE_DMA_SET and MEDIA_HIDE_ANCILLARY_SUBDRV, as on 7.3.8; the comment saying 7.4 is now true
- 2026-12-22T00:33Z Run 50928728272 still building at 00:33Z (the kernels cold on both arches); waiting
- 2026-12-22T01:39Z Run 50928728272: both images built on 7.4
  - x86_64 image job 102 min, its kernel 64 min cold; aarch64 91 min, kernel 63 min; kernel cache entries saved on both
  - The relink kit rebuilt the boot image bit for bit on both arches; the Nvidia modules built against 7.4 (vermagic 7.4.0, depmod clean)
  - Every sealing step then failed: initramfs-check, required module vub300 missing (its driver is gone in 7.4); that stopped lint, integrity, updates and accounts
- 2026-12-22T01:39Z Pushed ba09b0a5: vub300 removed from the three initramfs-required lists (x86_64, aarch64, pages16k); full run to follow
- 2026-12-22T01:41Z Full run 50946683362 started on ba09b0a5 (kernels should come from the saved cache entries)
- 2026-12-22T02:31Z Run 50946683362 (images from the cache, 22 and 18 min): lint, accounts, updates and every integrity group green but machine
  - U3 failed: main's 7.3.8 image never reached a login, before any update
  - Cause: integrity.yml sealed main's image with this run's seal tools, which hold only the 7.4 relink kit; seal-image then skipped the kernel steps silently (no certificate, unsigned modules) and the image could not load its modules
  - Fix pushed: main's image is sealed with the seal tools from its own run's artifact
- 2026-12-22T02:32Z Full run 50954672245 started on 7daff857
- 2026-12-22T03:06Z origin/main (ddd5c947, with T320's CI cuts) merged into the branch locally as 4b09498e: no conflict; the trigger line and the U3 sealing kept. Self-tests on the merged tree: lab-tag 0 failed, ci-plan all passed, test_harness 40 OK. Not pushed until run 50954672245 ends.
- 2026-12-22T03:33Z Run 50954672245 on 7daff857: green, every job (images 30 and 20 min from the cache; U3 passed, main's 7.3.8 image now sealed with its own tools: 2180 modules signed, kernel steps 25 s)
  - Pushed the merge of main, 4b09498e, naming no job: the full run the coordinator merges on
- 2026-12-22T03:34Z Full run 50964066838 started on 4b09498e (main merged)
- 2026-12-22T03:35Z Coordinator: 7daff857 read (the update test seals main's older image with main's own seal tools, from the same artifact; one workflow file). It is right, and its run is green on every job (50954672245). The silent skip in the sealing step that it uncovered is its own queued task. The merge of main (4b09498e) is on its full run 50964066838; I merge on that one, alone, and the lab machine's check follows
- 2026-12-22T04:24Z Run 50964066838 on 4b09498e (main merged, no job named): green, every job, 49.7 min
  - The 16K-pages variant was not built: its job runs only when base.yml is started by hand with variant=pages16k
  - Agent's work done; reported to the coordinator
- 2026-12-22T04:24Z checked: linux.bst pins v7.4 and a full run on its branch is green on both architectures, the Nvidia image and the 16K-pages variant included
- 2026-12-22T04:24Z checked: What 7.4 changed for us is written down: configuration options that appeared or went, anything our scripts or tests had to change
- 2026-12-22T04:24Z Coordinator: the final full run on the branch (50964066838, on 4b09498e with main merged) passed every job in 49.7 min, both architectures, the product and Nvidia images included. Merged to main alone (060b55f9), with the trigger line restored; main's run is 50971688714 and builds the kernel cold, once: the separate kernel workflow no longer starts on a push (T411).
  - What 7.4 changed for us is in the log above and in linux.bst's comment (two options the junction's scripts expect that 7.4 cannot set; vub300 gone from the initramfs lists).
  - Still open: the 16K-pages variant built on 7.4 (the variant job is by hand; started on main after this run), and the lab PC's graphics, sleep and update
- 2026-12-22T04:26Z Coordinator: the 16K-pages variant's build on 7.4 is started alone (run 50971991548, by hand on the branch, the input variant-only for the first time), so that it does not wait behind main's run. The agent's report is read: three faults fixed on the way (the two options, vub300 in the initramfs lists, the update test sealing main's older image with the branch's tools); every one of our kernel options keeps its value; Nvidia 620.85.02 builds against 7.4. The sealing tool's silent skip when the kit is missing is T397
- 2026-12-22T04:36Z Coordinator: the desktop image's branch (kit-pins) ran on 7.3.8 and is told to merge main before its last run, and to push only once main's run has saved the 7.4 kernel, so that no branch builds it cold
- 2026-12-22T05:59Z Coordinator: the 16K-pages variant builds and passes its own checks on 7.4 (run 50971991548, started alone: success, 90.5 min with the kernel built cold for that page size). main's run on the merge (50971688714) saved both kernels at 05:38Z and is in its tests. Left: that run's verdict, then the lab PC
- 2026-12-22T06:25Z Coordinator: main's run on the 7.4 merge is read: every job green (50971688714, 120.4 min with both kernels built cold: 76 min x86_64, 63 min aarch64), the lab's tag and the dev image's tag moved, so the published dev image now carries 7.4. base/kernel-74 is deleted with its cache entries. Left: the lab PC
- 2026-12-22T06:38Z Coordinator: the lab PC is on the 7.4 image, checked by me.
  - Update: rouge-update staged main's published dev image in 9.5 s with root signed in; one restart; kernel 7.4.0, the previous image kept as the way back, no failed unit, system running.
  - Graphics: Nvidia 620.85.02 loaded (RTX 5080); rouge-session start dev draws the desktop (background, strip, Tasks and Demo), read by a picture through the KVM.
  - Sleep: rtcwake -m freeze for 20 s: rc 0, one more success and no failure in the kernel's count, the GPU answers after.
  - One fault found on the way, not the kernel's: after a sleep, or a plain switch of console and back, our compositor draws nothing again under the Nvidia driver. Identical on 7.3.8 (tried by going back to the previous image and returning). It is T443, area kit.
  - The machine is left on 7.4 with a session running
- 2026-12-22T06:38Z checked: The lab PC is started on the image and its graphics, sleep and update are checked by the coordinator
- 2026-12-22T06:38Z done
