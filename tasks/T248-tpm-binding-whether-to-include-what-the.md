---
id: T248
title: TPM binding: whether to include what the boot stub loads beside the signed image (PCR 12, 13)
status: done
owner: t246-signers
area: os
created: 2026-12-19
updated: 2026-12-27T03:22Z
---

## Goal

Decide what the TPM binding of the machine area says about what the boot stub loaded beside the signed boot image (PCR 12: kernel arguments from add-ons and the firmware, credentials; PCR 13: extension images).

Today the binding does not include them; T218 closes the ways in by other means, and a binding would make a planted file lock the disk instead of being ignored, which is a recovery cost.

Left open by T218

## Done when

- [x] A proposal with the cost at each update and what recovery looks like, and the owner's or the coordinator's decision recorded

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
- 2026-12-25T12:24Z The OS coordinator's decision: when the disk's key is bound to the start of the computer, both are included, each at the value of a clean start.
  - It comes after a recovery way exists, so that a planted file can never lock a person out for good.
  - It is written into spec 21 and a decision record together with T246, whose question is with the owner.
- 2026-12-25T12:24Z blocked: The owner's answer to T246: both go into the same decision record.
- 2026-12-27T03:22Z unblocked
- 2026-12-27T03:22Z checked: A proposal with the cost at each update and what recovery looks like, and the owner's or the coordinator's decision recorded
- 2026-12-27T03:22Z done

## Result

Both are included in a binding, at the value a clean start gives them, once a binding is built (Q138). Written in spec 21, section 6.6.

- It costs nothing at an update, since our images load nothing beside the signed one.
- A planted file would keep the secrets shut; a unit of the verified system removes it and restarts, saying which.
- A way to recover comes before any binding.
