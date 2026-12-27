---
id: D110
title: Shared config sits in one small encrypted area, opened by the TPM or by any user signing in
status: decided
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/04-state-model.md
  - specs/21-boot-integrity.md
  - specs/proofs/file-plan.md
---

# D110: Shared config sits in one small encrypted area, opened by the TPM or by any user signing in

The machine's shared config ([D35](D035-share-wifi-bluetooth.md)) is kept in one small encrypted area of the machine's own. The TPM opens it at boot. If the TPM refuses, any user signing in opens it, through a spare key kept in their own folder.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's recommendation. It closed open question Q55. Three smaller choices were taken as recommended and not separately confirmed; they are listed below.

**Built:** the area, opened at boot by the TPM (`os/files/machine-area/`). **Not built:** the spare key in each user's folder, and the mode for a machine without a TPM. Such a machine gets no area today, so no account can be made on it. Since [D188](D188-no-security-chip-the-product-refuses-a-variant-installs.md) the product image refuses to install there, and a separate variant is to carry that mode.

## Context

Shared config is the hostname, every saved Wi-Fi network with its password and every paired Bluetooth device with its keys ([D30](D030-shared-config.md), [D33](D033-hostname-in-shared-config.md), [D35](D035-share-wifi-bluetooth.md)). It must be readable before anyone signs in, so a Bluetooth keyboard works at the sign-in screen. The OS is not encrypted ([D28](D028-verified-os-encrypted-users.md)). Without protection, someone holding the disk could read every Wi-Fi password, or plant a Bluetooth keyboard that the machine would then trust.

Terms:

- **TPM:** the machine's security chip. It can hold a key and use it only when the machine has started our genuine, signed system.
- **LUKS2:** the standard Linux disk-encryption format. A **keyslot** is one of several independent secrets that can each open the same encrypted volume.

The design ([04-state-model.md](../specs/04-state-model.md) section 3.6):

- The area is a small LUKS2 image file on its own part of the disk, beside the users' folders, so nothing is encrypted twice.
- **One TPM keyslot.** Its secret is computed inside the TPM from a key that the TPM uses only under our signed boot. It is not a blob sealed by the TPM: anyone can build a sealed blob that our boot would accept, and could then plant an area of their own.
- **One keyslot per user.** Its secret is 32 random bytes kept in that user's encrypted folder. When the TPM refuses, the first user to sign in opens the area and the TPM slot is enrolled again.

The question put to the owner was: "One small encrypted area, opened by the security chip at boot or by any user signing in. Recommended: yes."

## Options considered

From [04-state-model.md](../specs/04-state-model.md) section 3.6.4:

| Alternative | Why it lost |
| --- | --- |
| A usual TPM keyslot, sealed rather than computed | Anyone can build an area that opens with it |
| User keyslots keyed by the password | Needs a hook on every password change and reset |
| A separate partition | One more partition; users' folders are already image files |
| A TPM-only layer under the whole data partition | User data encrypted twice; a TPM refusal locks out every user |
| Each shared item sealed separately | Better against an old copy being put back, but judged too complex |
| Authenticated encryption (dm-integrity) | Marked experimental, and still blind to an old copy |
| Firmware (EFI) variables | Readable by any OS booted on the machine, and tiny |
| Nothing protected | Wi-Fi passwords readable from the disk; a keyboard could be planted |

## Why

The owner: "Yes." No reason was recorded beyond accepting the recommendation.

The orchestrator's reasons, from the spec: someone with the disk can neither read the area nor plant anything in it; a TPM refusal does not lock users out, because any user's sign-in opens it; and almost all of it is systemd and cryptsetup as they are, with a small unit and keyslot handling of our own.

## Taken as recommended, not separately confirmed

In an earlier listing the same day, the recommendation included these. The owner's "Yes" was to the main design; these were not asked again.

- **An older copy being put back is accepted.** Someone who has the disk twice can put back a copy taken earlier. A network or device removed since comes back; the case that matters is a lost keyboard that becomes trusted again. A check with a generation number was proposed and not adopted.
- **On a machine with no TPM, the area is left unprotected and setup says so.** Its key is kept in a plain file, so everything works as with a TPM, but nothing is protected offline.
- **Renewing the area's key when a user is removed is optional.** Removing a user wipes their keyslot. A former user who copied the area's key could still read the area later, if they get at the disk. An administrator can renew the key; it is not automatic.

## Proof findings

The proof experiment ([proofs/file-plan.md](../specs/proofs/file-plan.md) step 4; Fedora, in a VM, with a software TPM) showed the design works, including opening through a user's slot when the TPM refuses. It added two requirements:

- **Size.** btrfs inside the area needs about 109 MiB at least, so the area is 128 MiB.
- **Every manual open must disable external tokens.** systemd's own opening at boot never falls back to LUKS2 tokens. Plain `cryptsetup open` does, and opened the area through a token planted in a substituted header. Every open outside systemd's path passes `--disable-external-tokens --key-slot N`.

## Costs and accepted consequences

- Any user of the machine can open the area offline with their own secret and read every Wi-Fi password and Bluetooth key. Settings hides them, but that is not a cryptographic barrier.
- An older copy can be put back (above).
- LUKS2 has 32 keyslots, so one TPM slot and at most 31 users.
- On machines without a TPM, shared config is not protected offline.
- Until a user signs in after a TPM refusal, the machine has no saved networks or devices.
- Not yet built on our image. Not tested: the area at 128 MiB, an area built from outside with a sealed slot, putting back an older copy.

## Supersedes and superseded by

Supersedes nothing. It refines [D30](D030-shared-config.md) and [D35](D035-share-wifi-bluetooth.md) by deciding how shared config is protected, and the "shared values" part of [D31](D031-runtime-cache.md) that still stands. The account cards of [D111](D111-account-cards.md) live in the same area.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 3.6: the design, what someone with the disk can and cannot do, and the alternatives.
- [21-boot-integrity.md](../specs/21-boot-integrity.md) section 7.3: what is lost on machines without a TPM.
- [proofs/file-plan.md](../specs/proofs/file-plan.md) step 4: the proof.
