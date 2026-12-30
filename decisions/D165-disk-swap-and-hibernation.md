---
id: D165
title: Rouge will have swap on disk and hibernation
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D426, D571]
refines: [D135]
specs:
  - specs/04-state-model.md
  - specs/22-sleep-and-power.md
---

# D165: Rouge will have swap on disk and hibernation

Rouge will have swap on disk and hibernation. Both are needed; neither is built, and when they arrive is not set.

**Status:** decided on 2026-12-17 by the owner. It answers the hibernation question left open by [D135](D135-sleep-choices.md) on whether, not on how or when ([Q115](../specs/open-questions.md), [Q162](../specs/open-questions.md)).

## The decision, in the owner's words

> "Ok. As long as we're tracking a task to have disk swap + hibernation that's fine. We'll need both."

## The context

The owner had asked what the OS's swap strategy was. The answer was that the image had no swap of any kind, and that the specs intended compressed memory only (zram), with no swap on disk and no hibernation in the first version ([04-state-model.md](../specs/04-state-model.md), [22-sleep-and-power.md](../specs/22-sleep-and-power.md) section 5). Earlier, on 2026-12-14, the owner had tabled hibernation while expecting that it would probably be needed by launch.

The reasons the specs had left both out:

- **Hibernation.** Rouge boots with Secure Boot and a locked-down kernel ([D102](D102-os-integrity-guarantee.md)). Mainline Linux refuses to hibernate under lockdown: the saved memory image could be altered on disk before it is resumed, and it holds the users' keys. Doing it safely needs an encrypted, authenticated image, which released Linux does not have. Two patch series that would add it were under review upstream when spec 22 was written.
- **Swap on disk.** It would hold the decrypted memory of every signed-in user, outside their encrypted folders.

## Options considered, and why

The owner stated that both are needed and gave no reason with it. No options were compared at this point. The options for how to reach hibernation are in spec 22, section 5, and are not chosen:

- carry one of the unmerged series in our kernel;
- wait for upstream to merge one, and prepare the disk layout and the key design meanwhile;
- weaken lockdown, which breaks D102 and is not proposed.

## What it costs, and what is not known

The orchestrator's observations.

- **Compressed memory comes first.** A zram device needs no disk, no key and no change to the layout, and it is what a machine short of memory needs soonest (board task T085). Swap on disk then sits behind it.
- **Swap on disk must be encrypted.** For swap alone, a key made at each boot and never stored is enough. Hibernation needs the opposite: a key that survives a power-off, released only to the same verified OS, which means a TPM policy of its own.
- **The disk layout.** The layout is one btrfs partition ([D101](D101-disk-layout.md)). A swap file on btrfs needs its own subvolume, with no copy-on-write, checksums, compression or snapshots. A hibernation image needs room for the memory in use, on machines with 16 to 64 GB.
- **Hibernation waits on kernel work that is not ours.** Either the project carries cryptographic code that upstream has not accepted, in the trust chain of D102, or it waits. Until then the protection against a flat battery is the one in spec 22: wake before the battery is critical, save, and power off cleanly.
- **When.** Not set. The first laptops are the reason it matters: a sleeping laptop that cannot hibernate drains until it is empty.

## Links

- Sleep and power: [specs/22-sleep-and-power.md](../specs/22-sleep-and-power.md), section 5.
- The state model: [specs/04-state-model.md](../specs/04-state-model.md).
- Open points: tracker Q115 and Q162; board tasks T085 (compressed memory) and T086 (swap on disk and hibernation).
