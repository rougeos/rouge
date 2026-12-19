---
id: T261
title: Hardware variants: a variant's boot pieces on the EFI partition, kept in step with the image
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T11:42Z
---

## Goal

The Mac hardware coordinator's need beside T-no-TPM (2026-12-19): a variant's boot pieces on the EFI partition (on Apple Silicon: the second stage of its loader, U-Boot and the device trees), written at install and kept in step at every update and rollback, so that the machine starts on its own. Today bootc and our sealing write systemd-boot and the signed UKI only. To find: where a variant declares such files, who copies them and when (install, update, rollback), what happens when an update is interrupted between the pieces and the image, and what signing means on a machine whose firmware does not check ours

## Done when

- [ ] A proposal with a trial, then the form chosen, built and in the variant guide
