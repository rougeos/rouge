---
id: T261
title: Hardware variants: a variant's boot pieces on the EFI partition, kept in step with the image
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T00:50Z
---

## Goal

The Mac hardware coordinator's need beside T-no-TPM (2026-12-19): a variant's boot pieces on the EFI partition (on Apple Silicon: the second stage of its loader, U-Boot and the device trees), written at install and kept in step at every update and rollback, so that the machine starts on its own. Today bootc and our sealing write systemd-boot and the signed UKI only. To find: where a variant declares such files, who copies them and when (install, update, rollback), what happens when an update is interrupted between the pieces and the image, and what signing means on a machine whose firmware does not check ours

## Done when

- [ ] A proposal with a trial, then the form chosen, built and in the variant guide

## Log

- 2026-12-19T13:41Z started
- 2026-12-19T13:41Z Coordinator: started, now that T260's stage one is on main. Stage one of this task is a proposal with trials (an agent, in a virtual machine on the Mac); the form is chosen from it before anything is built into the image
- 2026-12-19T13:42Z started
- 2026-12-19T13:42Z Read the install, seal, update and fallback paths at origin/main and the installer on base/delivery-install; making a trial VM (build/mac-vm-esp) from base run 50490206019 to list the ESP after install, update and rollback
- 2026-12-19T13:43Z Coordinator: the Mac side's answers relayed to the agent as claims (one fixed path read by a first stage with no second slot; the piece built from the kernel's device trees, their loader and U-Boot, about 3 to 14 MiB; a second, per-machine file written once at install and never touched by updates; the device tree cannot come from the UKI on that machine). Asked the agent to examine rather than accept: a rename on FAT under a power cut, and the promise that a piece made for one image starts the previous one
- 2026-12-19T13:44Z The other team's answers received (via the coordinator): one fixed-path piece, m1n1/boot.bin, built from the deployment's device trees, plus a per-machine vendorfw file never touched by updates; UKI device trees ruled out for that family. Read bootc 1.17.6 (no boot counting in the composefs backend; rollback only reorders entries; global UKI addons are not reverted at rollback), systemd 261.5's stub (dtb/dtbauto and addon device trees) and Linux's vfat rename (a rename over a file is three unordered writes without dirsync). VM image downloading
- 2026-12-19T13:48Z Trial VM disk being sealed and installed (run 50490206019); a second image B (same build, sealed with a stamp) being sealed and pushed to a trial registry in the OrbStack machine, for the update and rollback listings and the cut-off trials
- 2026-12-19T13:59Z Cut-off trial on the VM's real ESP (stand-in 14 MiB piece): the protocol the other team proposed (write .new, fsync, rename over, fsync the folder) followed by a power cut 1.3 s later left /m1n1/boot.bin EMPTY: the folder fsync wrote the FAT (old chain freed) but not the renamed file's directory entry, and the boot-time fsck.fat then truncated boot.bin to 0 bytes and kept the new piece as /FSCK0000.REC. Repeating it, then trying a protocol that holds the old file open and fsyncs the renamed file
- 2026-12-21T00:42Z Resumed after an interruption of the harness. Remaining: a check of the VM left running, at most an hour of cut-off trials for a write protocol on FAT that no power cut can leave unstartable, then build/esp-pieces/proposal.md
- 2026-12-21T00:50Z Loop cut trials: the proposed protocol on the ESP as systemd mounts it emptied boot.bin in 6 of 6 cuts (c3, c3b, l1, three l1b), always through the boot-time fsck.fat -a. With the ESP mounted dirsync the first cut left boot.bin whole; a batch of six more dirsync cuts and three of 'hold the old file open, fsync the renamed file' is running. Offline: fsck.fat -a on the cross-linked state a dirsync rename can leave for one sector write truncates the SECOND entry in folder order, so boot.bin must come first in its folder
