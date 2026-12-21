---
id: T086
title: Swap on disk and hibernation (D165)
status: queued
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-17T21:58Z
---

## Goal

The owner, 2026-12-17, after being told the image has no swap and that the specs intended compressed memory only: "As long as we're tracking a task to have disk swap + hibernation that's fine. We'll need both."

(D165). So Rouge gets swap on disk and hibernation, in addition to compressed memory (T085, which goes first).

What stands in the way, from spec 22 section 5:
- a locked-down kernel refuses to hibernate, because the saved memory could be altered on disk and holds users' keys;
- released Linux has no encrypted, authenticated hibernation image, and two series that would add one are under review upstream.

Swap on disk would hold signed-in users' decrypted memory, so it must be encrypted; a swap file on our one btrfs partition needs its own subvolume with no copy-on-write, checksums, compression or snapshots.

Boot integrity (D102) is not to be weakened for this.

Open points are Q115 and Q162: which way to hibernation (carry an unmerged series in our kernel, or wait for upstream and prepare), how the swap and the hibernation image are encrypted and tied to the TPM, how much disk they take and where, and by when.

## Done when

- [ ] The state of the upstream work on hibernation under lockdown checked again, with the options and a recommendation put to the owner
- [ ] A design for encrypted swap on disk and for the hibernation image: keys, TPM policy, place and size in the disk layout
- [ ] Encrypted swap on disk works, with compressed memory in front of it, tested in every build
- [ ] A laptop hibernates and resumes with Secure Boot and lockdown on, and moves from sleep to hibernation before its battery runs out
- [ ] Specs 04, 21 and 22 say what was built
