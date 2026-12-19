---
id: T248
title: TPM binding: whether to include what the boot stub loads beside the signed image (PCR 12, 13)
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T07:52Z
---

## Goal

Decide what the TPM binding of the machine area says about what the boot stub loaded beside the signed boot image (PCR 12: kernel arguments from add-ons and the firmware, credentials; PCR 13: extension images). Today the binding does not include them; T218 closes the ways in by other means, and a binding would make a planted file lock the disk instead of being ignored, which is a recovery cost. Left open by T218

## Done when

- [ ] A proposal with the cost at each update and what recovery looks like, and the owner's or the coordinator's decision recorded

## Log

- 2026-12-19T07:52Z assigned: coordinator
