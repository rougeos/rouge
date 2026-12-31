---
id: T474
title: Apple Silicon Rouge-only install and standalone firmware updates (no dual-boot macOS required)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-30T07:18Z
---

## Goal

Owner direction (2026-12-22): "Ok, that's fine for now. But at some point I'll want us to support rouge-only installs + updates over time."

Design and build a Rouge-only Apple Silicon install and firmware update flow (alongside Q300 and Q114) so a Mac can run Rouge without keeping a full macOS installation, while still receiving updated Broadcom Wi-Fi/Bluetooth firmware (via on-device HTTP Range fetch of Apple's Recovery/BaseSystem DMG into SEP-authenticated machine storage, never redistributing vendor binaries) and keeping Apple's required boot/coprocessor firmware updated.

## Done when

- [x] Design Rouge-only Apple Silicon partition layout (minimal required Apple boot/Recovery containers + Rouge) and standalone on-device firmware update flow integrated with Q300/Q114
- [ ] Verify a Rouge-only install boots cleanly with Wi-Fi, Bluetooth, and Touch ID without a full macOS partition and can refresh radio firmware on-device

## Log

- 2026-12-23T16:04Z Drafted the Rouge-only Apple Silicon install and standalone firmware update plan:
  - The machine keeps what it needs to go back to macOS without a second computer (about 8 GiB instead of 40 to 60 GiB for a full dual-boot install), giving the rest of the disk to Rouge.
  - Per-machine radio, camera tuning, and install-time light-sensor calibration data live in the machine's encrypted area with versioned rollback, aligning with Q300 and Q114.
  - Routine radio and camera tuning refreshes run through a separate on-device updater, keeping boot-time extraction offline.
- 2026-12-24T06:58Z OS coordinator (#9601) ruled on T474 Phase 2:
  - Machine-area state lives under /var/lib/rouge/area/services/rouge-apple-fwextract/ (StateDirectory=, 0700), with a small post-rouge-machine-area.service oneshot copying only the single factory file (no manifest/generations until Phase 4 updater).
  - Verified read-only on bare-metal M1 that the light-sensor calibration is not present in DT, iBootSystemContainer, or NOR/NVMe SysCfg and requires a one-time macOS capture.
  - Holding the reader until the manual hardware batch at the end, when both manual steps will go into one owner inbox question.
- 2026-12-24T09:54Z Noted os-coordinator #9844 (T916, ccfa7f54b): when Phase 2 adds state under /var/lib/rouge/area/services/rouge-apple-fwextract/, declare its size limit in /usr/lib/rouge/area.d/rouge-apple-fwextract.conf (<= 4 MiB, sized for atomic replace; os/docs/service.md).
- 2026-12-26T11:31Z Recorded OS decisions D426 and D425 (os-coordinator #10982) for the macOS-side Apple Silicon installer:
  - D426 (T086): reserve a last-on-disk encrypted-swap placeholder partition sized to RAM (clamped 8-32 GB, omitted on disks under 128 GB), left empty with custom GPT type GUID BC2FDF53-86F8-4C70-8013-660B36E36A98 so nothing activates unencrypted swap.
  - D425 (T1540): align Apple Silicon UEFI boot-counting and the signed EFI boot-failure screen with OS when its second phase begins.
- 2026-12-27T15:10Z Implemented and unit-tested T474 Phase 2 (--stage-als-cal) in hardware/apple/fwextract/ (85/85 tests pass): keeps apple/aop-als-cal.bin excluded from untrusted APFS extraction, reads only /var/lib/rouge/area/services/rouge-apple-fwextract/aop-als-cal.bin via openat O_NOFOLLOW|O_NONBLOCK (regular file, 1..=65536 bytes, clean skip if absent), checks sealed-firmware anti-shadowing, and atomically publishes apple/aop-als-cal.bin (0644) + manifest-als.json under .fwextract.lock without touching other subsystems. Waiting on os-coordinator to add usr/lib/rouge/area.d/rouge-{name}-*.conf to variant-check BOUND before wiring rouge-apple-fwextract-als.service and area.d conf in variants/apple/.
- 2026-12-27T16:41Z Pushed mac/t474-als-biometrics (971660255) wiring area.d/rouge-apple-fwextract.conf, rouge-apple-fwextract-als.service, config.bst, allowed-paths, and fwextract.bst pin 62ed2c99d015ac6262c8ba17d8c9e853fe8c0c08 on top of fc0859799. Local BuildStream sandbox build passed; warm Apple variant-only CI run 52139148199 is in progress.
- 2026-12-27T18:30Z Warm-intended Apple variant CI run 52139148199 on mac/t474-als-biometrics (971660255) passed all checks (lint sources, variant-check apple, bootc container lint, firmware check, initramfs_required, seal-image); handed to os-coordinator for D186 merge onto main.
- 2026-12-27T18:37Z The branch is read by the OS coordinator: the unit, the service's folder and the two pins with all the code they bring in. It lands beside the thirteenth joint branch.
- 2026-12-27T18:40Z Phase 2 packaging merged onto main at 831c39738 (os-coordinator #13992: rouge-apple-fwextract-als.service, area.d/rouge-apple-fwextract.conf, config.bst, fwextract.bst pin 62ed2c99d). Verified ancestry and deleted merged branch mac/t474-als-biometrics and its Actions caches.
- 2026-12-27T19:28Z Verified Phase 2 packaging live on bare-metal M1 booted from sealed run 52139148199 image (matching main 831c39738 Apple elements): rouge-machine-area applied /usr/lib/rouge/area.d/rouge-apple-fwextract.conf (1 MiB btrfs qgroup on /var/lib/rouge/area/services/rouge-apple-fwextract, 0700 owned by rouge-apple-fwextract), and rouge-apple-fwextract-als.service exited 0 with clean skip when aop-als-cal.bin is absent, 0 failed units.
- 2026-12-29T09:55Z Completed Phase 3-4 engineering design for Rouge-only Apple Silicon installs and standalone on-device firmware refresh:
  - Minimal Rouge-only NVMe layout retains only iBootSystemContainer, the ~2.5 GiB APFS Stage-1 boot stub, and RecoveryOSContainer (~8.5 GiB total) alongside Rouge ESP, btrfs root, and D426 swap placeholder.
  - Proposed two-tier SEP-authenticated firmware store (Option A) keeping active.json (A/B SHA-256 manifest) and per-machine ALS calibration inside the existing 1M machine-area quota while storing non-secret content-addressed blobs in /var/lib/rouge/machine/apple-firmware (capped at 64 MiB, verified against active.json on every boot, zero generic machine.area changes).
  - Cycle-free boot order splits pre-area ISC extraction (Touch ID) from post-area store/APFS staging ahead of wireless-load, NetworkManager, and bluetooth, keeping network and block-device access strictly separated across units.
  - Sent Option A to os-coordinator for alignment before starting Phase 3 implementation.
- 2026-12-29T09:56Z The OS coordinator agrees to where the firmware is kept: the list in the machine's encrypted area, the files by their hash on the machine's own subvolume.
  - A Mac that still has macOS keeps its Wi-Fi without the machine area, as today.
  - A Mac without macOS needs a way to fill the store again with no network, after a reset for instance.
  - Both are answered before the building starts.
- 2026-12-29T10:01Z A Mac that runs only Rouge has its firmware without a network: it can be read from the recovery partition, which stays on the disk, also after a reset.
  - That is built first, on its own.
  - The store and the updater, which only bring newer firmware, come after it and hold nothing up.
- 2026-12-29T10:14Z Implemented T474 Phase 3a on mac/t474-phase3a (0ca6704101ba) and recorded D302:
  - Added single-source offline Recovery extraction (--source auto|macos|recovery) with bounded unpacking and sealed-volume verification so Rouge-only Macs extract Wi-Fi, Bluetooth, and camera tuning offline without a macOS partition or network connection, while dual-boot Macs remain unchanged and independent of the machine's encrypted area.
  - Added read-only udev access for the internal Recovery partition on nvme-apple and full unit/adversarial test coverage (94/94 fwextract tests, 25/25 variant_check, service-check, log-lines PASS).
  - Verified live on the M1 laptop extracting all Wi-Fi, Bluetooth, Touch ID, and camera tuning files offline from the Recovery container; handed mac/t474-phase3a to os-coordinator for review.
- 2026-12-29T10:15Z os-coordinator (#18451) read and accepted mac/t474-phase3a (0ca6704101ba, 94/94 tests PASS) for merge to main alongside mac/kernel-rev9 once CI run 52494834895 finishes. Follow-up after merge: bump os/elements/variants/apple/fwextract.bst to the merged commit (plus note Recovery extraction time in README) with a variant-only run, then verify a live auto-mode start with the macOS partition hidden before closing.
- 2026-12-29T13:25Z Phase 3a is on main (c48e7a6ec5), together with the ninth revision of the Mac's kernel.
- 2026-12-29T13:29Z Pushed mac/t474-fwextract-pin (fcfe22129) bumping os/elements/variants/apple/fwextract.bst to c48e7a6ec5 and documenting dual-boot vs Recovery start times in hardware/apple/fwextract/README.md; warm Apple variant-only CI run 52530954883 is running.
- 2026-12-29T15:41Z Apple variant-only CI run 52530954883 on mac/t474-fwextract-pin (fcfe221291) passed 100% green (lint sources + variant apple aarch64, 129.8 min). Handed to os-coordinator for D186 merge onto main.
- 2026-12-29T15:44Z mac/t474-fwextract-pin merged onto main at 68c194bfc7 (os-coordinator #18698). Triggered Apple variant-publish=true from main for signed rev9 + T474 Phase 3a image.
- 2026-12-29T17:11Z Run 52555524696 built and cached rev9 + T474 Phase 3a on main (84.8 min) before stopping on a lint (sources) flake; cleaned up merged mac/t474-fwextract-pin branch/caches and triggered warm variant-publish=true run 52571761072 on latest main (1deb5f689c, including the read-back fix).
- 2026-12-30T07:18Z checked: Design Rouge-only Apple Silicon partition layout (minimal required Apple boot/Recovery containers + Rouge) and standalone on-device firmware update flow integrated with Q300/Q114
- 2026-12-30T07:18Z Verified T474 Phase 3a offline Recovery extraction live on the M1 laptop running 1.20261229.9471 (7.4.0-rouge-apple rev9) with the macOS partition hidden from udev:
  - rouge-apple-fwextract --source auto detected source=recovery and extracted all 29 core files (395.8 ms) and 8 ISP files (243.8 ms) = 37/37 files with zero macOS read.
  - Phase 4 (standalone on-device firmware refresher for newer radio firmware over time) remains tracked on this task.
