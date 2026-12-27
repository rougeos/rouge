---
id: T243
title: Hardware variants: the pattern for a machine family's kernel, firmware and boot pieces as elements
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-25T21:30Z
---

## Goal

A written, working way to add a machine family (its kernel, modules, firmware and boot pieces) as a hardware variant of the image, that another project can follow without the OS coordinator: the Mac hardware project is the first user

## Choice

Recorded as decided (D186):

the Mac project's kernel sources may be public;

its coordinator owns its folders here;

Apple's firmware is taken from the Mac's own macOS at install;

a variant is sealed with the product's keys.

Three were not clear. Here they are in plain words.

(a) Why a second arm kernel?

Our arm64 image has one kernel today. It runs in virtual machines and in our tests.

A Mac needs a kernel that differs in two ways: it carries the Mac project's drivers, which mainline Linux does not have yet, and it uses 16 KiB memory pages, which Apple's chips need.

So there are two ways to build it.

Two kernels: ours for virtual machines and tests, the Mac's for Macs. Cost, measured with a stand-in: about 84 minutes of one runner when the Mac kernel changes, 23 minutes otherwise, and a small cache entry.

One kernel: the Mac's, for every arm64 machine.

One build fewer, but every arm64 virtual machine and test would then run the Mac project's unfinished drivers and the larger pages, and a fault there would stop all our arm64 tests.

My lean: two kernels. The Mac is the only arm64 hardware we target today, so say if you would rather have one.

(b) A graphics library for the Mac.
The graphics card's driver lives in a library called Mesa. The Mac's graphics chip may need a newer copy of it than the one our base has.
Nothing to decide now: I leave it until the Mac project says the shared one is not enough.

(c) Publishing a Mac image that our own tests cannot start.
Our builds can make a Mac image and check what is in it, but they cannot start it: there is no Mac in our build service.
So "it starts" can only be shown by the Mac project's own tests on its Macs.
The question: may a Mac image for development be published on that basis? For a real release I would require a recorded start of that exact image on a Mac.
My lean: yes for development images.

1. Two kernels; a development image may be published once the Mac project's tests show it starts
2. One arm64 kernel for everything, the Mac's; a development image may be published once the Mac project's tests show it starts
3. Something else, or let us discuss

Lean: 1

## Answer

- 2026-12-21T04:13Z option 1: Two kernels; a development image may be published once the Mac project's tests show it starts; a. Yes for two kernels then. We'll need a non-mac arm64 image for qualcomm/nvidia laptops. b. Ok. Happy to use newer versions for everyone if available. c. Can we have apple silicon runners? Or would that not be enough?

## Done when

- [x] Options for where a variant's elements live and how a variant image is selected and built, with a recommendation, read and chosen by the coordinator before anything is built
- [x] The chosen form works: a variant image with a kernel that is not ours is built by the same workflow, sealed, and started in a VM;
  - the Nvidia image is expressed the same way or the difference is explained
- [x] A guide (os/docs/hardware-variant.md) that the Mac project's coordinator can follow with its own list of elements, and its answer that it could
- [x] What a variant may not change (the shared user space, disk formats, the sealing chain) is written and checked by a lint

## Log

- 2026-12-19T04:58Z started
- 2026-12-19T04:59Z started
- 2026-12-19T04:59Z Read D176, spec 36, 28, sealing.md, another-kernel.md, base.yml, the Nvidia elements and the Mac project's note; next: measure with bst show which cache keys move for each way of selecting a variant
- 2026-12-19T05:04Z Measured with bst show (no build): a new project option 'variant' with a variant kernel, a variant stack and a variant-id under conditionals moves 0 of 790 (aarch64) and 0 of 801 (x86_64) cache keys for the default build;
  - the variant build changes only system, initial-scripts, initramfs, firmware and the oci/ stacks and images. Nvidia as a value of the same option moves only oci/ elements (none cached).
  - Adding an option to project.conf does move the workflow's own GitHub cache entry names (FDSDK_KEY hashes project.conf): to be fixed in the same change.
  - BuildStream 2.8.2 junction overrides can replace any element of ours. The Mac project's repository is private.
- 2026-12-19T05:05Z Proposal written (build/variants/proposal.md, not tracked). Recommends: elements in os/elements/variants/<name>/ owned by the other project, sources fetched by pinned ref from its repository;
  - a 'variant' project option (0 keys moved, measured); built, sealed, published by our workflow with the product;
  - a lint on layerkeep's owner maps; Nvidia in the same form later (no cached element moves).
  - Seven stages; stage 1 (their kernel as an element, a dispatch-built TEST image) is blocked on their kernel sources being public. Seven questions for the owner.
  - Waiting for the coordinator to choose the form.
- 2026-12-19T05:06Z Coordinator: read the proposal (build/variants/proposal.md, working material).
  - Form chosen: a variant's element files in os/elements/variants/NAME and os/files/variants/NAME, its sources elsewhere by pinned ref;
  - a project option 'variant' (default generic), measured to move no cache key of the generic build; built, linted and sealed by our workflow;
  - a lint on the owner map enforces what a variant may touch; the Nvidia image re-expressed later.
  - Stage 1 is built now with a stand-in variant that needs nobody's sources: our own kernel with 16 KiB pages.
  - The seven questions that are the owner's are in the inbox; only the first two hold the Mac project's own kernel as an element
- 2026-12-19T05:06Z asked: Hardware variants (the Mac project builds on this). The technical form is chosen and its first stage is being built with a stand-in.
  - Seven calls are yours; only 1 and 2 hold up the Mac kernel as an element in our builds. My lean is after each.
  - (1) The Mac project's repository is private, ours and its CI are public, and a published image with a GPL kernel must come with its sources: may its kernel tree and patches (later also its enclave and fingerprint services) be made public, at least the pinned commits our elements fetch?
  - Lean: yes.
  - (2) May the Mac project's coordinator own folders in this repository (os/elements/variants/apple), and who merges them to main?
  - Lean: it owns them, the OS coordinator merges when the variant's build is green, no new GitHub protection for now.
  - (3) Budget: a second arm64 kernel costs about an hour of runner per kernel change and a few GB of paid cache.
  - Lean: build the variant on every push to main from the cache (minutes), the kernel only when it changes.
  - (4) May the installer take Apple's firmware from the Mac's own macOS partition at install time, as Asahi does, never redistributed by us? Lean: yes.
  - (5) May the Apple image carry a different Mesa (the Mac project's fork) than the shared one, and where would its Flatpak graphics extension be published? Lean: decide later, when it is needed.
  - (6) Is a variant image sealed with the product's keys, as the Nvidia image is? Lean: yes, same keys.
  - (7) May a variant be published when our CI builds, checks and seals it but only the hardware project's own tests show it starts (CI has no Apple hardware and cannot boot a 16 KiB kernel)?
  - Lean: yes for dev and test images; a release needs a recorded start on hardware.
- 2026-12-19T05:09Z Coordinator chose the form: (c) leaning on (a), a 'variant' option, our workflow builds, lints and seals; stage 1 now with a stand-in variant pages16k (our own kernel recipe at 16 KiB pages).
  - Starting stage 1 on base/variants; no push before the coordinator says main's arm64 cache entry is back.
- 2026-12-19T05:11Z Stage 1, local: option 'variant' (generic, pages16k) and its conditionals in rouge/system, rouge/firmware, rouge/seal-tools, oci/stack and the two image elements;
  - variants/pages16k/ kernel (includes kernel/linux.bst whole, one command first sets 16 KiB pages and the release -pages16k in the arm64 defconfig, one last checks them), relink kit and an empty stack. bst show on the final tree:
  - 0 of 790 (aarch64) and 0 of 801 (x86_64) keys moved for the generic build;
  - the variant build differs in 18 elements, and kernel/linux.bst is not in it. os/tools/ci-keys computes the cache-entry names with the variant block and the plugin block cut: FDSDK d80a511ccf6fdd8594ed and KERNEL 3e4c9befaf8f796816eb unchanged on both architectures (Mac and Linux).
  - The 16 KiB configuration was tried on Linux 7.3.8 with freedesktop-sdk's scripts: no expected option missing, release 7.3.8-pages16k, kernel-check 0 missing.
- 2026-12-19T05:16Z Commit 7d189795 on base/variants (not pushed):
  - the option and conditionals, variants/pages16k (kernel, relink kit, stack),
  - os/tools/ci-keys (cache-entry names unchanged: FDSDK d80a511ccf6fdd8594ed, KERNEL 3e4c9befaf8f796816eb, kernel.yml's 96623e5842632739eba9 kept as it was, since kernel.yml never hashed os/files/kernel and so never shared base.yml's entry by name),
  - os/tools/variant-check (passes, and fails on a planted, a changed and a removed file, on synthetic maps), base.yml's dispatch-only variant job, mac-vm make --artifact, os/docs/hardware-variant.md. bst show on the committed tree:
  - 0 of 790 and 0 of 801 generic keys moved.
  - Waiting for the coordinator's word that main's arm64 cache entry is back before pushing.
- 2026-12-19T05:16Z Waiting on main's arm64 cache entry (T228; main's arm64 build running since 03:50 UTC), at the coordinator's request, before pushing and dispatching.
- 2026-12-19T05:57Z Merged origin/main (18737cfb); bst show against main's tree: 0 of 790 (aarch64) and 0 of 801 (x86_64) keys moved; cache names unchanged.
  - Pushed base/variants; dispatched base run 50451585681 (variant=pages16k, integrity and accounts off).
- 2026-12-19T06:06Z Run 50451585681: the arm64 image job restored freedesktop-sdk's missing artifacts in 31 s (a hit) and started Build at 06:02; the variant job is building its kernel cold.
- 2026-12-19T06:26Z Run 50451585681: the generic arm64 image job built in 7.6 min (06:02-06:10) and x86_64 in 11.6 min; both lints green.
  - The variant job is building its kernel cold; waiting with ci-wait (ends at 160 min).
- 2026-12-19T07:38Z Run 50451585681 green (96.7 min): variant job built the 16 KiB kernel cold in 84 min, saved its cache entry (0.13 GB);
  - variant-check pass (193,639 generic files, 188,408 identical, 5,230 kernel files replaced, 5,226 the variant's own); kernel-check 0 missing;
  - bootc lint 17 passed; initramfs guard passed (58 storage modules);
  - sealed (composefs digest df876acb..., cmdline keeps lockdown and sig_enforce).
  - On the real maps doctored: a planted file, a shared file changed by the variant's element and the same file changed in place each fail.
  - Fault found: load-image consumes its archive, so the artifact lacked the TEST image; fixed (upload before the checks) and dispatched again: run 50460861972.
- 2026-12-19T08:06Z Run 50460861972 green (22.8 min; the variant job 22.7 min warm, its kernel restored from its own entry): artifact image-pages16k-aarch64 now holds the TEST image.
  - Making the HVF disk with mac-vm (own folder build/variants/mac-vm, port 2297, so the shared mac-vm disk is untouched).
- 2026-12-19T08:11Z HVF start of run 50460861972's pages16k TEST image with os/tools/mac-vm (make --artifact image-pages16k-aarch64; 3000 modules signed at sealing):
  - kernel 7.3.8-pages16k, PAGESIZE 16384, system running with no failed unit, machine area open (dm-crypt btrfs at /var/lib/rouge/area; machine-area and accounts services active), root overlay with verity=require and metacopy, lockdown integrity, module.sig_enforce=1, VARIANT_ID=test-pages16k;
  - login 20 s, SSH 20 s. Stage 1 done on base/variants (head 91fb0da2), for the coordinator to review.
- 2026-12-19T08:14Z Coordinator: read the branch (19 files: the option and its conditionals, the stand-in variant's elements, ci-keys, variant-check's use in the workflow, the guide) and the two runs (50451585681 cold, 96.7 min; 50460861972 warm, 22.8 min);
  - on the merged tree ci-keys gives the same names as before (FDSDK d80a511c, KERNEL 3e4c9bef).
  - Merged into main as stage one, with the decision record D177, spec 28 section 11, and the device-tree line of section 8.6 corrected as an account of the Mac project's, not a test of ours.
  - Still open here: the Mac project's answer that it could follow the guide; the Nvidia image in this form; the owner's seven questions
- 2026-12-19T08:14Z checked: Options for where a variant's elements live and how a variant image is selected and built, with a recommendation, read and chosen by the coordinator before anything is built
- 2026-12-19T08:14Z checked: What a variant may not change (the shared user space, disk formats, the sealing chain) is written and checked by a lint
- 2026-12-19T08:14Z Coordinator: branch, worktree and the branch's cache entries deleted.
  - The variant kernel's entry had been saved under the branch and would be out of reach with it, so a run on main with variant=pages16k is started to save it where every branch can restore it (one cold kernel build, about 97 minutes of one arm64 runner).
  - Guide sent to the Mac project's coordinator with the question that closes item 3: does each piece it carries have a place
- 2026-12-19T08:16Z The Mac project's coordinator read the guide, the check and the example at 9b8c8b53 against its own list and answered piece by piece:
  - the kernel with its modules and relink kit, device trees (kept under the modules folder; it confirms the signed boot image must carry none, its loader builds the tree at start),
  - linux-firmware, its boot pieces as staged files, udev, hwdb, modprobe, kernel arguments and dracut settings all have a place.
  - Missing for a full variant: (A) D-Bus system policy and activation files and polkit actions or rules for its daemons; (B) PipeWire, WirePlumber and ALSA UCM2 configuration for its speakers;
  - (C) tmpfiles.d, optional; and two notes on the kernel: our recipe's check for more than 1000 modules (its slim kernel has 208) and the initramfs driver list, which is the generic one today.
  - Open on its side: whether freedesktop-sdk's Mesa builds the Apple GPU drivers. Stage 1b takes A, B, C, a variant's own initramfs list and the Mesa question
- 2026-12-19T08:16Z checked: A guide (os/docs/hardware-variant.md) that the Mac project's coordinator can follow with its own list of elements, and its answer that it could
- 2026-12-19T08:17Z Stage 1b: freedesktop-sdk 26.08.6's Mesa (26.2.8) builds the asahi Gallium and asahi (honeykrisp) Vulkan drivers on aarch64;
  - the aarch64 image carries asahi_dri.so, libvulkan_asahi.so and asahi_icd.aarch64.json. Whether that Mesa drives M3-M5 or a kernel whose DRM name is 'aurora' is not known.
- 2026-12-19T08:19Z Stage 1b on base/variants-2: variant-check's bound adds tmpfiles.d, PipeWire and WirePlumber conf.d, polkit rules.d named after the variant, and ALSA ucm2 under a vendor folder (freedesktop-sdk 26.08.6 has no alsa-ucm-conf, so our images carry no ucm2 at all);
  - D-Bus system.d and system-services and polkit actions must be named exactly in the variant's list. On the real maps of run 50451585681, doctored: one of each passes when listed;
  - an unlisted D-Bus policy, a wildcard in place of its exact name, and a replaced generic D-Bus policy, polkit action and PipeWire file each fail.
  - Sealing and the variant job now read os/files/variants/<name>/initramfs-required when the image's VARIANT_ID is <name> or test-<name>; pages16k carries one (the aarch64 list less qcom_q6v5_pas).
  - The kernel recipe's module floor is now a variable, min-modules (1000): BuildStream keys unchanged (0 of 791 and 802 moved), but the file changed, so the GitHub entry names KERNEL_KEY, kernel.yml's and the variant's move (one new save each; a restore by prefix still finds the same artifacts).
  - A variant overriding it to 300 resolves to '-gt 300' (bst show; reverted).
- 2026-12-19T08:19Z The Mac project's coordinator, on Mesa: our image's Mesa 26.2.8 looks for the kernel driver name 'asahi';
  - its kernel's GPU driver registers as 'aurora' and its M3 to M5 support needs its own Mesa branch (26.3 development).
  - So an M1 can be tried on our stock Mesa (with a name alias on its side), but its first target, the M5, needs the replaced-Mesa seam: the owner's question 5 in this task now holds the M5's graphics, where before it was hypothetical
- 2026-12-19T08:20Z Stage 1b committed on base/variants-2 (ac2f621d, from 114503c9, before the Node merge; not pushed). bst show on it: 0 of 791 and 0 of 802 generic keys moved, the variant kernel's key unchanged.
  - The variant kernel's cache entry is not saved yet: main's run 50464075195 is pending; waiting for it (end: 150 min), then one dispatch.
- 2026-12-19T09:41Z Coordinator: the 80 minutes without a log are a known wait, not a stall:
  - stage 1b is committed locally and its agent waits for main's run 50464075195 to save the variant kernel's cache entry (a cold kernel build of about 84 minutes that started at 08:52 UTC, because the first entry had been saved under a branch that was then deleted: my ordering mistake at the merge).
  - Expected about 10:15 UTC; the agent's wait ends at 10:50
- 2026-12-19T10:16Z Merged origin/main 7c3bb2a1 into base/variants-2: bst show against main, 0 of 796 (aarch64) and 0 of 807 (x86_64) generic keys moved; FDSDK and NODE entry names equal to main's;
  - KERNEL_KEY, kernel.yml's and the variant kernel's entry names move (the floor variable), as agreed. Pushed; dispatched run 50475241811 (variant=pages16k, integrity and accounts off).
- 2026-12-19T11:15Z Run 50475241811: generic image jobs green (aarch64 build 12 min, x86_64 10 min), but the variant job was still in Build after 55 min: it did not restore Node's new cache entry, so it compiled Node cold.
  - Fixed (the variant job restores and imports own-cache-node; 7c3bb2a1's Node landed after the job was written) and dispatched run 50480635604, which replaces the first (same concurrency group).
- 2026-12-19T11:40Z Run 50480635604 (base/variants-2 at 97048086, variant=pages16k): green in 24.3 min, variant job 23.3 min.
  - It restored main's vkernel entry by the prefix, so the kernel was not rebuilt. variant-check passed (190869 files the same, 5230 replaced, 5226 the variant's own). kernel-check: 0 missing. bootc lint: 17 passed.
  - The initramfs guard and sealing both used os/files/variants/pages16k/initramfs-required: 57 storage modules present (58 on the generic list).
  - Sealed, with lockdown and sig_enforce kept on the command line. Entries saved: vkernel 0.13 GB, kernel 0.13 and 0.11 GB, own elements 1.07 and 0.92 GB, fdsdk-x86_64 run entry 2.98 GB.
  - All six deleted after the run because main saves them again at the merge; the branch now holds 0 entries. Stage 1b is done on the branch and ready for review.
- 2026-12-19T11:41Z Coordinator: stage 1b read (the diff: the workflow's Node restore in the variant job, the floor of modules as a variable, sealing's choice of the variant's own driver list from VARIANT_ID, the new paths in variant-check with D-Bus and polkit action files only when named exactly)
  - and merged into main as 9ff26148 after run 50480635604 (24.3 min, variant job 23.3).
  - The branch, which held no cache entry, is deleted with its worktree.
  - The full run on main tests the generic images with the changed sealing tool; a dispatch with variant=pages16k on main follows, so that main's own entries exist
- 2026-12-19T11:43Z blocked: Stages one and 1b are on main.
  - What is left waits on the owner's seven questions asked in this task (public sources from day one and who owns and merges a variant's folder block the Mac project's CI-built variant; the replaced Mesa is now material for its M5 graphics), and on the seams of T260 and T261
- 2026-12-19T13:08Z Coordinator: on main after the merge:
  - the full run 50482986656 green in 44.4 min (the changed sealing tool under every test), and the variant build started by hand, run 50482997250, green with every test job:
  - the variant job took 17.3 min with Node and the variant kernel restored, against 84 min that morning when it compiled Node cold.
  - (Its 86 min in all include 44 min waiting behind the push run at the same commit.)
- 2026-12-21T04:07Z answered: 1. Yes, we can make it public. 2. Yes. 3. Why do we need a 2nd arm kernel? 4. Sure. 5. No idea what that means. 6. Yes. 7. No idea what you mean by that.
- 2026-12-21T04:09Z asked: Recorded as decided (D186):
  - the Mac project's kernel sources may be public;
  - its coordinator owns its folders here;
  - Apple's firmware is taken from the Mac's own macOS at install;
  - a variant is sealed with the product's keys.
  - Three were not clear. Here they are in plain words.
  - (a) Why a second arm kernel? Our arm64 image has one kernel today. It runs in virtual machines and in our tests.
  - A Mac needs a kernel that differs in two ways: it carries the Mac project's drivers, which mainline Linux does not have yet, and it uses 16 KiB memory pages, which Apple's chips need.
  - So there are two ways to build it. Two kernels: ours for virtual machines and tests, the Mac's for Macs.
  - Cost, measured with a stand-in: about 84 minutes of one runner when the Mac kernel changes, 23 minutes otherwise, and a small cache entry. One kernel: the Mac's, for every arm64 machine.
  - One build fewer, but every arm64 virtual machine and test would then run the Mac project's unfinished drivers and the larger pages, and a fault there would stop all our arm64 tests.
  - My lean: two kernels. The Mac is the only arm64 hardware we target today, so say if you would rather have one.
  - (b) A graphics library for the Mac. The graphics card's driver lives in a library called Mesa. The Mac's graphics chip may need a newer copy of it than the one our base has.
  - Nothing to decide now: I leave it until the Mac project says the shared one is not enough.
  - (c) Publishing a Mac image that our own tests cannot start. Our builds can make a Mac image and check what is in it, but they cannot start it: there is no Mac in our build service.
  - So "it starts" can only be shown by the Mac project's own tests on its Macs. The question: may a Mac image for development be published on that basis?
  - For a real release I would require a recorded start of that exact image on a Mac. My lean: yes for development images.
  - (1: Two kernels; a development image may be published once the Mac project's tests show it starts; 2: One arm64 kernel for everything, the Mac's; a development image may be published once the Mac project's tests show it starts; 3: Something else, or let us discuss)
- 2026-12-21T04:09Z Coordinator: the owner's four clear answers recorded as D186 (sources public; the Mac coordinator owns its folders, the OS coordinator merges on a green variant build; Apple's firmware from the Mac's macOS at install; variants sealed with the product's keys).
  - The three the owner did not follow are asked again in plain words: why a second arm64 kernel, and publishing a development image on the hardware project's own start tests; the graphics library is left until needed
- 2026-12-21T04:10Z Coordinator: the Mac coordinator confirms the fact given to the owner: Apple Silicon's IOMMU, display and graphics drivers need a kernel built with 16 KiB pages.
  - Its view on the open call:
  - two arm64 kernels, ours with 4 KiB pages for other arm64 machines and VMs, and its one kernel for M1 to M5;
  - that kernel also starts in a VM, so a start in a VM can be a smoke check in CI even though no Apple hardware is there.
  - It will send the public pinned ref once its sources are public (arranged with the owner), and will say when the Mac's graphics chips need their own graphics library
- 2026-12-21T04:13Z answered: option 1 (Two kernels; a development image may be published once the Mac project's tests show it starts);
  - a. Yes for two kernels then. We'll need a non-mac arm64 image for qualcomm/nvidia laptops. b. Ok. Happy to use newer versions for everyone if available. c. Can we have apple silicon runners? Or would that not be enough?
- 2026-12-21T04:14Z Coordinator: the owner's second answer recorded as D187:
  - two arm64 kernels (the owner's reason: a non-Mac arm64 image is needed for Qualcomm and Nvidia laptops, now in the vision);
  - a Mac image for development may be published on the Mac project's own start tests;
  - a newer graphics library for everyone preferred to a Mac-only copy.
  - The owner's question on Apple Silicon runners answered in the record:
  - GitHub's are macOS virtual machines without nested virtualization, so not enough;
  - what would be is a start in a VM on our arm64 runners and a Mac kept for tests (Q173).
  - All seven calls of this task are now answered
- 2026-12-21T16:37Z Coordinator: a gap in the variant mechanism, found by the Mac coordinator on its first full variant build (run 50834666387): the guide says a variant's dracut.conf.d file puts its drivers into the initramfs, but rouge/initramfs.bst is built from rouge/system.bst alone and never sees a variant's files; only the initramfs that sealing makes again does. The guard, which reads the first, failed on two modules.
  - The fix rides on base/variant-apple: rouge/initramfs.bst depends by a conditional on the variant's small config element (the fourth place that names a variant), and the guide says so
- 2026-12-22T00:51Z assigned: coordinator
- 2026-12-22T00:51Z blocked: No agent is on it. Three of four items are done; the last (a variant image with a kernel that is not ours, built by the same workflow, sealed and started) is being proven by the Mac variant's stages (T324): stage A is on main, stage B's run is in progress
- 2026-12-25T21:30Z unblocked
- 2026-12-25T21:30Z The last item is shown: the variant's image, with its own kernel, is built by the same workflow and sealed, and the laptop has started from main's image of it (T600, 2026-12-23). The Nvidia image keeps its own element, and the guide says why: it adds and replaces nothing.
- 2026-12-25T21:30Z checked: The chosen form works: a variant image with a kernel that is not ours is built by the same workflow, sealed, and started in a VM;
- 2026-12-25T21:30Z done

## Result

A machine family's kernel, firmware and boot pieces are elements of their own, built and sealed by the same workflow. The Mac's image is made this way and has started on a MacBook. A guide and a check say what such a variant may not change.
