---
id: D28
title: A verified, unencrypted OS; each user's folder encrypted and unlocked at sign-in
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D114, D120]
specs:
  - specs/04-state-model.md
  - specs/05-agent-runtime.md
  - specs/20-backup.md
---

# D28: A verified, unencrypted OS; each user's folder encrypted and unlocked at sign-in

The OS is verified but not encrypted. Each user's folder is encrypted separately and unlocked by that user's password at the sign-in screen, which is the only prompt after power-on. This was chosen over one shared encrypted volume unlocked in early boot.

**Status:** decided on 2026-12-10 by the owner. How exactly a folder unlocks was open (Q25); on 2026-12-11 [D120](D120-tpm-bound-user-folders.md) bound each folder key to the TPM as well as the password, with a recovery key. Which account service implements it was set on 2026-12-11 by [D114](D114-homed-behind-our-front-end.md): systemd-homed behind our own front end, if it passes a stress test.

## Context

Terms used here:

- **Verified:** the OS image is checked at boot by Secure Boot and by composefs, which checks every file of the read-only OS against the image's digest, so a modified OS does not run. It holds nothing secret, so it needs no encryption.
- **LUKS2:** the standard Linux disk-encryption format. A volume's key can be unlocked several independent ways (keyslots).
- **TPM:** a security chip that can hold keys and release them only when the machine boots the expected, signed software.
- **systemd-homed:** a systemd service that keeps each user's home as its own encrypted image, unlocked with that user's password.

The system is multi-user ([D22](D022-multi-user.md)). The owner asked whether we could "do the macOS thing where we ask for a user password at boot so that then we're already unencrypted", and what other distributions do. The answer compared two shapes and the usual Linux setups.

## Options considered

- **The macOS FileVault shape:** one data volume for everyone, unlocked in early boot by any enrolled user's password, after which that user is signed in. Users are then separated by file permissions only, and the password prompt is a second interface built into the early-boot environment.
- **Whole-disk encryption unlocked by the TPM**, with no prompt, as some distributions do. An earlier revision of the state model also put such a layer under the whole data partition; it was dropped because it encrypted user data twice and a TPM refusal locked out every user.
- **A verified, unencrypted OS with per-user encrypted folders**, unlocked at our own sign-in screen. Chosen.

## Why

The owner: "OS verified + user data encrypted sounds like the right approach (since we'll be putting everything that matters to the user in ~/ anyway)." Because everything that belongs to a user lives in their folder ([D25](D025-three-folders.md)), encrypting the folders protects what matters, and the OS can stay unencrypted and verified.

The state model adds what this gives compared with the FileVault shape: both give one password after power-on and then an unlocked desktop, but per-user encryption keeps users cryptographically separate (one user's files stay encrypted while another is signed in), and its prompt is the real sign-in screen, with every language, keyboard layout and accessibility feature.

## Costs and accepted consequences

- **Nothing of a user's runs before they sign in.** After a reboot, a user's agents wait for them; a one-time "restart and resume" for updates is proposed (Q49).
- **Encrypted folders cannot share files.** Each user stores and updates their own apps, runtimes and container images ([D34](D034-no-shared-cache.md)).
- **Bluetooth at the sign-in screen** needs some state outside any user's folder. That led to a small shared config store ([D30](D030-shared-config.md)), which itself needs protecting offline (Q55).
- **Backups run only while the user is signed in**, because the backup key lives inside their encrypted folder ([20-backup.md](../specs/20-backup.md) section 5.2; that design is not yet decided).
- **A forgotten password loses the folder**, unless the user kept a recovery key.
- **systemd-homed is little used on desktops so far**; GNOME OS named it a blocker for its stable release. A proof experiment is planned, with our own account service as the fallback (Q52).

## Supersedes and superseded by

Nothing. It changed open question Q25: there is no longer a single data volume unlocked at boot. Refined by [D114](D114-homed-behind-our-front-end.md), which chose the account service and closed Q52, and by [D120](D120-tpm-bound-user-folders.md), which binds each folder to the TPM as well as the password.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 2 (this decision and its costs), section 1.3 (the disk), section 8.1 (accounts and unlock) and section 12 (prior art: Android, macOS, ChromeOS).
- [05-agent-runtime.md](../specs/05-agent-runtime.md) section 2, "Lifecycle": agents and sign-in.
