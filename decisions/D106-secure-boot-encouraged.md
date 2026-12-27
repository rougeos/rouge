---
id: D106
title: Secure Boot is strongly encouraged, not mandatory
status: decided
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D428]
specs:
  - specs/21-boot-integrity.md
  - specs/08-base-build.md
---

# D106: Secure Boot is strongly encouraged, not mandatory

Rouge installs and runs on a machine with Secure Boot turned off. Secure Boot is strongly encouraged, and the OS says clearly when it is off.

**Status:** decided on 2026-12-11 by the owner, against the orchestrator's recommendation. It answers one of the choices grouped under Q104. It limits where the guarantee of [D102](D102-os-integrity-guarantee.md) holds: on a machine with Secure Boot off, it does not.

## Context

Secure Boot is a feature of the PC's firmware (UEFI, the program that starts before any OS). With it on, the firmware runs a boot program only if it is signed by a key the firmware trusts. It is the first link of the chain that delivers [D102](D102-os-integrity-guarantee.md): the firmware checks our signature on the boot loader and on the kernel file, and the kernel file carries the fingerprint against which every OS file is checked when read ([21-boot-integrity.md](../specs/21-boot-integrity.md) section 2).

The orchestrator recommended making Secure Boot mandatory for the product, with a separate, clearly labelled developer mode for installing without it ([21-boot-integrity.md](../specs/21-boot-integrity.md) sections 7.2 and 12). The question put to the owner was: "Secure Boot mandatory, with a clearly labelled developer mode. Recommended: yes."

What happens with Secure Boot off was measured before the decision, in tamper test T10 (x86_64, in GitHub Actions, with throwaway test keys; [08-base-build.md](../specs/08-base-build.md) section 9). The same installed disk, booted with Secure Boot off, boots and runs normally. Nothing stops a modified kernel file or boot loader. The TPM, the machine's security chip, records a different Secure Boot state (PCR 7 differs), but only a secret sealed to that state would notice, and none exists yet.

## Options considered

From [21-boot-integrity.md](../specs/21-boot-integrity.md) section 12, question 2:

1. **Required for the product, with an explicit, labelled developer mode without it.** Recommended.
2. **Required always.**
3. **Optional, with a warning.** The spec advised against it, because the guarantee could lapse without anyone noticing on a machine whose firmware loses its settings.

The owner chose a form of option 3: optional, strongly encouraged, and stated clearly when off.

## Why

The owner: "No, but strongly encouraged." No further reason was recorded.

For context only, not as the owner's reason: two of the first hardware targets ([D117](D117-first-hardware.md)) are Apple Silicon Macs, which have no UEFI Secure Boot in the sense PCs do. How the guarantee applies to them is Q114, which was being researched when this was decided.

## Costs and accepted consequences

- **On a machine with Secure Boot off, the hard guarantee of D102 does not hold.** A modified kernel file or boot loader runs, and nothing on the machine refuses it. OS files are still checked against the fingerprint inside whichever kernel file booted, but nothing proves that file is ours.
- **The OS must say so clearly**, at setup and in Settings. The exact wording and the places where it appears are not designed.
- **The notice is not proof.** A modified system can simply not show it ([21-boot-integrity.md](../specs/21-boot-integrity.md) section 3.5). Only the TPM refusing a secret sealed to the Secure Boot state can show it, and no such secret exists yet. Until one does, tamper test T10 has no pass criterion it can check.
- **What a user's password opens on such a machine.** Later the same day, user folders were bound to the TPM as well as the password ([D120](D120-tpm-bound-user-folders.md)). A binding that includes the Secure Boot state means a system booted with Secure Boot off cannot open them; on a machine that runs with Secure Boot off all the time, what the binding is tied to is not designed (Q104).
- The risk named in the recommendation comes with the decision: on a machine whose firmware resets its settings, Secure Boot can go off without the user acting. The notice is the only mitigation decided so far.
- The developer mode proposed with the recommendation is no longer needed in order to install without Secure Boot. Debug builds are handled by [D107](D107-separate-debug-key.md).

## Supersedes and superseded by

Supersedes nothing. It refines [D102](D102-os-integrity-guarantee.md) and [D103](D103-integrity-guarantee-scope.md): their statements stand, and they now hold only on machines with Secure Boot on. It settles one part of Q104. [D120](D120-tpm-bound-user-folders.md) and [D121](D121-signing-keys.md) settled two more the same day; the design work left is still Q104.

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md) section 7.2 (Secure Boot policy), section 3.5 (what the user sees) and section 12 (the remaining choices).
- [08-base-build.md](../specs/08-base-build.md) section 9: tamper test T10 and its measurements.
