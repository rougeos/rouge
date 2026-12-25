---
id: T248
title: TPM binding: whether to include what the boot stub loads beside the signed image (PCR 12, 13)
status: in-progress
owner: t246-signers
area: os
created: 2026-12-19
updated: 2026-12-25T10:44Z
---

## Goal

Decide what the TPM binding of the machine area says about what the boot stub loaded beside the signed boot image (PCR 12: kernel arguments from add-ons and the firmware, credentials; PCR 13: extension images).

Today the binding does not include them; T218 closes the ways in by other means, and a binding would make a planted file lock the disk instead of being ignored, which is a recovery cost.

Left open by T218

## Done when

- [ ] A proposal with the cost at each update and what recovery looks like, and the owner's or the coordinator's decision recorded

## Log

- 2026-12-19T07:52Z assigned: coordinator
- 2026-12-19T09:10Z From T218: in a test run, a TPM state shared by many VM starts that were ended without an orderly TPM shutdown went into dictionary-attack lockout,
  - and a credential sealed by systemd-creds was refused ('No locks available') while the machine area (its key is created exempt from the lockout) still opened.
  - To answer here: what repeated power cuts do on a real TPM to anything of ours sealed without that exemption, and whether a failed decrypt on a policy mismatch counts as a failed try
- 2026-12-25T09:57Z assigned: t246-signers
- 2026-12-25T10:03Z started
- 2026-12-25T10:03Z Note for the goal: today no PCR is bound at all, so PCR 12 and 13 are part of the binding's design
- 2026-12-25T10:03Z Proposal in the T246 design: bind both at their empty value, after a recovery way exists; policy mismatch is not counted as a failed try in the reference TPM; to be tried on hardware
- 2026-12-25T10:44Z Correction to the earlier entry: PCR 12 and 13 are not zero in the running system. systemd extends a separator into them in the initrd, so a binding names the value of a clean start, the same for PCR 7. Shown in a virtual machine.
