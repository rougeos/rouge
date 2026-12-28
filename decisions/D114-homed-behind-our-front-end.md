---
id: D114
title: Accounts build on systemd-homed behind our own front end, if it passes a stress test
status: superseded
date: 2026-12-11
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by:
  - D134
refined_by: []
specs:
  - specs/04-state-model.md
  - specs/proofs/file-plan.md
  - specs/23-accounts-build.md
---

# D114: Accounts build on systemd-homed behind our own front end, if it passes a stress test

> **Superseded on 2026-12-14 by [D134](D134-own-account-service.md):** homed failed the stress test this decision was conditional on, and the owner chose to replace it with our own account service.
>
> The front end itself was kept buildable for two weeks after that and was removed from the source on 2026-12-28 (T1503). The last commit that holds it is `8aeb1c7123e5`.

User accounts and the unlocking of each user's encrypted folder are built on systemd-homed, with our own front end making every call to it. This holds on condition that it passes a stress test on our own image; if it fails, we write our own account service. Two stated exceptions to the three-folder rule ([D25](D025-three-folders.md)) come with it.

**Status:** decided on 2026-12-11 by the owner, on the orchestrator's conditional recommendation. It closed open question Q52. The stress test has not been run.

## Context

**systemd-homed** ("homed") is a systemd service that keeps each user's home folder as a self-contained encrypted image, unlocked with the user's password, and carries a signed record of the user. It provides what [D28](D028-verified-os-encrypted-users.md) asks for: one encrypted folder per user, unlocked at sign-in.

The proof experiment ([proofs/file-plan.md](../specs/proofs/file-plan.md) step 1; Fedora with systemd 262, in a VM, not our image) found:

- **What works:** one encrypted image per user, two users, a folder locked whenever its user is signed out, and signing in from a folder's image alone on the same machine.
- **It fights a read-only root** ([D25](D025-three-folders.md)). A root owned by the system breaks homed's mapping of the user, and the folders became unusable. An immutable root was worse: after a password change, neither the old nor the new password opened the folder, on two users, and recovery failed.
- **What works with a read-only root:** a read-only mount over the root, which our own front end lifts for every change to the user's record and at sign-out, then puts back. Leaving it in place at sign-out made sign-out fail, and one record update in that state crashed homed.
- **homed keeps two entries of its own in the root:** `.identity`, its signed record of the user, and `.identity-blob/`, a folder of public items such as the picture.

## The two exceptions to D25

1. **The root is briefly writable** while an account change or a sign-out is in progress. While the mount is lifted for a signed-in user, that user's own programs could write in the root for that moment.
2. **The root holds homed's two entries** beside `apps`, `config` and `user`.

## Options considered

1. **homed behind our own front end, with the two exceptions.** Recommended, on condition of the stress test.
2. **homed with a small carried patch** so that it works with a read-only root. Mentioned in the spec as an alternative to the wrapper; it would still leave homed's two entries.
3. **Our own account service.** It would keep nothing in the root and need no window, and could add "restart and resume" and TPM unlock. Several engineer-months (an estimate).

The question put to the owner was: "Keep systemd-homed behind our own front end, with two small exceptions to the three-folder rule, if it passes a stress test. The alternative is writing our own. Recommended: homed, conditionally."

## Why

The owner: "Ok." No reason was recorded beyond accepting the recommendation.

The orchestrator's reasons, from the spec: homed already does the hard parts (encrypted images, locking, resizing, signed records), and the proof showed them working; our own service costs months; the cheapest way to keep homed is to accept both conflicts with D25 as stated exceptions.

## The condition

The stress test runs on our own image: sign-in, password change, record update and sign-out with the read-only mount in place, repeated, with no homed crash and no folder left mounted ([04-state-model.md](../specs/04-state-model.md) section 14, step 10). It has not been run. When this decision was made its pass threshold was not written down; the orchestrator wrote it the same day, as a proposal, in section 14.1 of that spec.

## Costs and accepted consequences

- D25's "exactly three" and "nothing writes to the root" now each have a stated exception.
- homed is brittle around its record. It keeps three copies of it; when it could not write one of them, the copies disagreed and the user was locked out for good. Nothing may ever block homed's writes.
- Our front end must own every call to homed, and the sign-in screen talks to the front end, not to homed.
- homed cannot today bind a folder to the TPM as well as the password, which [D120](D120-tpm-bound-user-folders.md), decided the same day, requires. The spec proposes doing it in our front end without changing homed (21-boot-integrity.md section 3.4); not built or tested.
- homed's machine-side copy of each record holds the password hash; it is kept in the encrypted machine area ([D111](D111-account-cards.md)).
- Few desktops ship homed yet; GNOME OS named it a blocker for its stable release in February 2026.

The owner then asked whether to use systemd at all, or write our own. That was a separate question, Q113, decided later the same day in [D123](D123-keep-systemd.md): systemd stays.

## Outcome of the stress test

The test ran at full counts on 2026-12-12 and failed. One power cut during a password change left a user whom neither the old nor the new password let in: homed destroys the old password's key slot before any copy of the new record exists. The recovery key repaired it, but the test's first fail condition forbids needing one. The failure is homed's own, not our front end's, so the condition this decision set is not met.

The decision is not changed by this record. The choice it foresaw, a small carried homed patch or our own account service, is open as Q120 and is the owner's. The detail is in [23-accounts-build.md](../specs/23-accounts-build.md) sections 5.2 and 6.12.

## Supersedes and superseded by

Supersedes nothing. It refines [D25](D025-three-folders.md) with two stated exceptions, and [D28](D028-verified-os-encrypted-users.md) by choosing the account service. It closed Q52.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 1.1 (the folder and homed's entries), section 8.1 (homed or our own) and section 14 (the stress test, step 10).
- [proofs/file-plan.md](../specs/proofs/file-plan.md) step 1: the proof.
