---
id: D120
title: Each user's folder key is bound to the TPM as well as the password, with a recovery key
status: decided
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D464]
specs:
  - specs/21-boot-integrity.md
  - specs/04-state-model.md
---

# D120: Each user's folder key is bound to the TPM as well as the password, with a recovery key

Each user's encrypted folder opens only with both the user's password and this machine's TPM, under our signed system. Each user also has a recovery key. Recovery keys are to be held through cloud services the project will introduce.

**Status:** decided on 2026-12-11 by the owner. Earlier the same day the owner leaned towards offering this only as an option, off by default; this decision replaces that lean. It settles one of the choices grouped under Q104 and bears on Q25. The design is open (Q104), and nothing is built.

## Context

Each user's folder is encrypted and opened at sign-in ([D28](D028-verified-os-encrypted-users.md)). With the password alone, two attacks remain ([21-boot-integrity.md](../specs/21-boot-integrity.md) section 3.4):

- someone who takes the disk can try passwords offline, as fast as their hardware allows;
- a system that looks genuine but is not, for example our system patched in memory, or started with Secure Boot off ([D106](D106-secure-boot-encouraged.md)), opens the folder when the user types their password.

The **TPM** is the machine's security chip. It can make a key usable only when the machine has started our genuine, signed system. Binding the folder key to it as well as to the password closes both attacks: guesses must go through this machine under our system, and a modified system cannot open the folder even with the right password. The cost: moving the disk to another machine, a failed TPM, a cleared TPM or Secure Boot turned off all need the recovery key.

## The sequence

1. The orchestrator recommended binding, with a recovery key per user ([21-boot-integrity.md](../specs/21-boot-integrity.md) section 12, question 1).
2. The owner asked: "What does Apple do? Because this can make recovery much harder. Managing the key might be easy in an enterprise context, but less so for consumers. I would maybe have it as an option so that future enterprise customers can do it? What do you think?"
3. The orchestrator answered that macOS always binds the disk key to the hardware and adds the password, with a 24-character recovery key that is kept in iCloud Keychain or shown to the user (Apple Platform Security guide, FileVault section, read 2026-12-11). It added, from memory and not checked, that Windows and ChromeOS also bind to the hardware and rely on an online account for recovery. Since this project has no such account service, it agreed with making binding an option, off by default.
4. The owner then decided: "Ok, in that case I would do it. We will introduce cloud services anyway."
5. The orchestrator asked the owner to confirm its reading: bind by default, as Apple does, with recovery keys held by the project's future cloud services. The owner: "Yes. Correct read."

## Options considered

From [21-boot-integrity.md](../specs/21-boot-integrity.md) section 12, question 1:

1. Password only.
2. **Password and TPM, with a recovery key per user.** Chosen.
3. TPM and a short PIN instead of a password.

And, from the exchange above: binding as an option, off by default.

## Why

The owner's words are in steps 4 and 5: bind by default, as macOS, Windows and ChromeOS do, with recovery keys to be held through cloud services the project will introduce. The owner gave no reason beyond the comparison with those systems and the plan for cloud services.

The orchestrator's reasons for binding, from the spec: it is the only design in which a modified system cannot open a user's folder even with the right password, and it makes a weak password impossible to attack offline.

## Costs and accepted consequences

- **Recovery is harder.** Moving the disk, a failed or cleared TPM, a firmware reset or Secure Boot turned off all need the recovery key.
- **No cloud service exists yet.** Until one does, the user keeps the recovery key themselves. How it is kept, and what setup asks of the user, is not designed.
- **systemd-homed cannot do this binding today** ([D114](D114-homed-behind-our-front-end.md)). The spec proposes a route without changing homed: our sign-in screen passes homed a value derived from the password by the TPM, rather than the password itself. Not built or tested.
- **What the binding is tied to when Secure Boot is off is not designed.** Secure Boot is optional ([D106](D106-secure-boot-encouraged.md)); a binding that includes the Secure Boot state refuses to open on a machine where it changes.
- **Macs have no TPM** as PCs do (Q114).
- Whether the folder key stays in memory during sleep is open (Q115, under [D119](D119-sleep-and-power.md)).
- Backups are not affected: they are opened by password or recovery key, not the TPM ([20-backup.md](../specs/20-backup.md)).

## Supersedes and superseded by

Supersedes nothing; it replaces an earlier lean, not a decision. It refines [D28](D028-verified-os-encrypted-users.md) (how a folder unlocks) and [D102](D102-os-integrity-guarantee.md) (it extends the guarantee to user data).

## Where the detail lives

- [21-boot-integrity.md](../specs/21-boot-integrity.md) section 3.4 (what binding adds and costs, and how to build it) and section 12.
- [04-state-model.md](../specs/04-state-model.md) section 8.4: the TPM-resident key it would derive from.
