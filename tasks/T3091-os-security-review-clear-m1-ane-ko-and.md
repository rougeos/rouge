---
id: T3091
title: OS security review: clear M1 ane.ko and remove blacklist ane (T2621 / T615)
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T20:08Z
parent: T2621
---

## Goal

Complete the final OS security review of the M1 ANE kernel driver (ane.ko, H13 only) and remove 'blacklist ane' so /dev/accel/accel0 loads cleanly on Apple Silicon M1 images (flipping ane from FAIL to PASS -> 53/58 on the M1 hardware matrix, T615).

Owner (2027-01-01): "Yes, let's do the review now, we're wasting time. Let's move. We need the matrix to be 100%."

Context:
- Confined os/services/dictation/ (UID/GID 863, rouge-accel 846, 72-accel-rouge-apple.rules stripping uaccess, Ed25519 + SHA-256 signed models only) already passed 3 rounds of two-harness outside security reviews and DT1-DT3 Flatpak/unprivileged refusal tests, and landed in Image 36.
- Real M1 /dev/accel/accel0 silicon execution already passed 18/18 Level 0/1 ops + 24-layer Cohere Transcribe 2.0 Nano (0% WER, 0 IOMMU/DART faults, 0 kernel taint).
- What remains: OS's own security reading of ane.ko (confirming DART IOMMU containment, memory/UAPI bounds, and that unprivileged users & Flatpaks cannot open /dev/accel/accel0 once loaded), then removing 'blacklist ane' from os/files/variants/apple/modprobe.d/50-rouge-apple.conf, updating the blacklist guard in os/services/dictation/tests/integration.rs to assert live confinement instead, and verifying on the M1 Air.

## Done when

- [ ] OS security review of M1 ane.ko (DART containment, UAPI/memory bounds, device-node permissions & Flatpak/unprivileged refusal when loaded) completed and any findings fixed
- [ ] 'blacklist ane' removed from os/files/variants/apple/modprobe.d/50-rouge-apple.conf, integration test updated to verify confinement with ane.ko loaded, and CI green (x86_64, aarch64, variant=apple)
- [ ] Verified live on M1 Air (/dev/accel/accel0 present, root:rouge-accel 0660, no uaccess, unprivileged/Flatpak open refused, 0 taint/faults) and ane flipped to PASS in hardware/apple/hil/SUPPORT.md

## Log

- 2027-01-01T18:34Z started
- 2027-01-01T18:37Z The driver is read at the commit that image 42 pins (15052e09a8 of our kernel fork): first half by the coordinator. An outside reading and an independent reader of ours are at work on the same files.
  - Three things are tried on the M1 Air when image 42 is on it: a client killed in the middle of a job, sleep and wake with the module loaded, and an access outside a job's memory.
- 2027-01-01T18:41Z On the M1 Air, with the driver loaded by hand: the accelerator's node is for the system and the dictation service's group only, and an ordinary person's program is refused. A program killed in the middle of a job, seven times, left the engine working, with no error, and the next job gave the same result as before. Left: sleep and wake, and an access outside a job's memory.
- 2027-01-01T18:48Z The review is finished: three readings, every point judged. The driver may be loaded on the M1 Air.
  - The image loads it on the plain M1 only, the chip that it was tried on. The same holds the newer driver back on the M2 and later.
  - Its counters are off.
  - A list of repairs goes to the kernel before other people get an image with it.
  - Left: sleep and wake and a forced error on the M1 Air, and the Mac image's build (branch base/neural-engine).
- 2027-01-01T18:53Z Sleep and wake on the M1 Air pass with the driver loaded: once idle, and once right after a job. The next job gave the same result as before, with no error. Left: the forced error, last, when no work is open there.
- 2027-01-01T19:37Z The repairs of the driver for the next kernel are read by the coordinator; two small changes are asked before they are pushed.
- 2027-01-01T19:47Z The driver's repairs are read in their last form and released for the public kernel branch (2c2eb3a54c). Image 44 takes them.
- 2027-01-01T19:50Z The repaired driver is published in the kernel rev11 and pinned; its image is being built (run 53190524253). The last test on the M1 Air waits for it.
- 2027-01-01T20:08Z The Mac image with the driver loading by itself is built and its checks pass (run 53183099007). The image to try on the M1 Air is the next one, with the repaired driver in it.
