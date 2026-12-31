---
id: T1877
title: Publish the Mac's development image, signed, from main
status: in-progress
owner: t1546-signature
area: os
created: 2026-12-27
updated: 2026-12-28T17:48Z
blocked: The second publication by hand comes from main, once the twentieth joint branch is on it (tests run now).
parent: T1546
---

## Goal

A Mac that runs the system from its own disk gets its updates from the published, signed development images, as other computers do.

Publishing a Mac image for development is decided (D187), and publishing under rouge-dev from main as well (D189). Today no run publishes one: the variant is built by hand only and its image is a file of the run.

## Done when

- [x] A run on main, started by hand, publishes the Mac image under rouge-dev with a name of its own, signed with the key the image already asks for
- [x] It holds no firmware of Apple's or of its radio chips' maker (D186), checked before the push
- [ ] A Mac installed on its own disk updates to a newer published one and goes back

## Log

- 2026-12-27T07:03Z assigned: t1546-signature
- 2026-12-27T07:03Z Begins now, on the tenth joint branch, which holds the installer's part for given partitions (T1876). First a short plan, then the job.
- 2026-12-27T07:03Z Mac-side notes for T1874 on-disk NVMe install and updates:
  - Moving tag convention: ghcr.io/rougeos/rouge-dev:apple (with versioned tags matching os/files/update/steps and rouge-update) works cleanly for rouge-install --follow.
  - Firmware check note (D186): /usr/lib/firmware/apple/avd-fw-v2-t0.bin is Rouge's own MIT-licensed clean-room AVD init stub (os/elements/variants/apple/avd-fw.bst), not Apple or Broadcom proprietary firmware; all proprietary Apple/Broadcom firmware is extracted at runtime into /run/rouge-apple-firmware/firmware.
  - Expected image contents (already in variants/apple/stack.bst on main): T261 esp-bundle (esp_piece=m1n1 bundle), Apple kargs (50-rouge-apple.toml including firmware_class.path=/run/rouge-apple-firmware/firmware), machine-secret, fwextract, biometrics, audio-dsp, and rouge-power.
- 2026-12-27T07:07Z started
- 2026-12-27T07:07Z Plan written: the variant's TEST image, tag apple in rouge-dev, signed by the job that signs today, a firmware check on the sealed image. Building it on base/mac-dev.
- 2026-12-27T07:15Z Built on base/mac-dev (one signed commit, not pushed): publishing jobs, signature and tags for one image, firmware check, apple-VERSION in the updater. Local checks pass; signing, read-back and tags tried against a local registry. Not run in the workflow yet.
- 2026-12-27T07:17Z Rehearsal started by hand on base/mac-dev (run 52074023976).
- 2026-12-27T07:18Z The Mac's coordinator: nothing on any Apple Silicon Mac needs a file of linux-firmware's brcm/ or cypress/ folders. Leaving them out stands.
- 2026-12-27T08:10Z Rehearsal 52074023976 built the image and stopped at the variant check, which did not yet know the program built against the kernel's types. The coordinator's repair merged into base/mac-dev and pushed; rehearsal started again.
- 2026-12-27T08:12Z The first rehearsal (52074023976) built the Mac image and stopped at the check of what a hardware variant may change: the new program of T276 is compiled against the types of the image's own kernel, so it differs there.
  - The check now knows that one program, and still refuses an image without it (6844bc4b4). The rehearsal runs again: 52079493582.
- 2026-12-27T09:08Z Rehearsal 52079493582 is green (57 min): the firmware check passes on the sealed image, the 16 KiB image starts under emulation (login after 95 s), signature read back and the tags' rule tried on a local registry. Duration written into os/docs/hardware-variant.md.
- 2026-12-27T09:16Z The rehearsal is green (run 52079493582, 57 minutes): the Mac's image is sealed, read for firmware that must not be in it, started under emulation, signed and tagged against a registry on the runner.
  - Read by the coordinator and merged into the eleventh joint branch.
  - Left: the first real publication, a run of main started by hand after the landing.
- 2026-12-27T10:56Z The work is finished and joined to base/joint-11 (7fd966975). After the landing the coordinator starts the first publication from main by hand.
- 2026-12-27T10:56Z blocked: the eleventh joint branch's landing; then the first publication from main
- 2026-12-27T11:34Z The eleventh joint branch's full run started at 11:34Z on 022977caf (run 52102315716).
- 2026-12-27T14:12Z The way of publishing is on main since 14:00Z (90c7e62ba). The first publication waits for the owner's answer on the images' names (T2074).
- 2026-12-27T15:46Z blocked: On main. The first publication for Macs waits for the owner's answer on the images' names (T2074).
- 2026-12-28T05:49Z blocked: The Mac's image gets a name of its own first (T2074, D449), with the seventeenth joint branch. The first publication from main follows right after that landing.
- 2026-12-28T13:56Z unblocked
- 2026-12-28T14:02Z started
- 2026-12-28T14:02Z The first publication from main has started, by hand: run 52310679686, on c7099415f. It is read for Apple's firmware before anything is pushed.
- 2026-12-28T15:42Z Run 52310679686 is still building the Mac's image, 100 minutes in. It is watched; its result comes here when it ends.
- 2026-12-28T16:08Z checked: A run on main, started by hand, publishes the Mac image under rouge-dev with a name of its own, signed with the key the image already asks for
- 2026-12-28T16:08Z checked: It holds no firmware of Apple's or of its radio chips' maker (D186), checked before the push
- 2026-12-28T16:08Z The Mac's development image is published from main for the first time (run 52310679686, green): under its own name, signed with the key that the image asks for, and read for Apple's and the radio maker's firmware before the push. Left: a Mac installed on its own disk updates to a newer one and goes back.
- 2026-12-28T17:48Z blocked: The second publication by hand comes from main, once the twentieth joint branch is on it (tests run now).
