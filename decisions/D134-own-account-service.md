---
id: D134
title: We own the account service end to end; systemd-homed is replaced
status: decided
date: 2026-12-14
decided_by: owner
supersedes:
  - D114
superseded_by: []
refined_by: []
specs:
  - specs/04-state-model.md
  - specs/23-accounts-build.md
---

# D134: We own the account service end to end; systemd-homed is replaced

Rouge's own service creates, unlocks, locks and re-keys each user's encrypted folder. systemd-homed, which did this until now behind our front end, is replaced.

**Status:** decided on 2026-12-14 by the owner, who also confirmed the same day that homed is replaced as a whole rather than kept in part ("Let's replace as a whole"). The rest of how the service is built is the orchestrator's direction for a first implementation, and that implementation has to pass the same stress test homed failed.

## Context

[D114](D114-homed-behind-our-front-end.md) kept systemd-homed for accounts on one condition: that it pass a stress test on our own image. The test was run on 2026-12-12 and failed ([23-accounts-build.md](../specs/23-accounts-build.md) sections 6.12 and 6.13):

- Once in 34 password changes cut short by a power loss, neither the old nor the new password opened the user's folder. homed removes the old password's key slot before any copy of the new user record is written. The recovery key opened the folder; the test forbids needing it.
- After homed re-adopted folders whose records were lost, five sign-ins were refused for lack of disk space.

Two more properties of homed were measured and do not fit the product: every password change needs the recovery key, and a user's folder image does not share free space the way [D101](D101-disk-layout.md) intends.

## Options considered

1. **Carry a patch to homed** that writes the new record before removing the old key slot. Small, and upstream merged the same kind of fix for homed's fscrypt backend in November 2026. It means building our own systemd, which loses the public build cache for most of the image ([D18](D018-from-source-base.md)), and the recovery key would still be needed at every password change.
2. **Our own account service**, replacing homed.
3. The orchestrator's recommendation was to build option 2 as a trial, judge it with the stress test, and choose afterwards.

## Why option 2, decided outright

The owner's reasons, in their words: "let's own the account changes so that we fix the bug. We will add cloud services later anyway, which will need a service to plug into, so might as well own this end to end."

The orchestrator adds one of its own: accounts are where the product departs furthest from a standard Linux system (one encrypted folder per user holding exactly `apps`, `config` and `user`, [D25](D025-three-folders.md)), so this is the component least likely to stay off the shelf.

## Direction for the first implementation

The first point is confirmed by the owner. The others are the orchestrator's and are not yet confirmed by the owner or by a test.

- **homed is removed as a whole.** It cannot be kept in part: one daemon owns the user record, the password flow and the storage, and the defects are in those.
- **What is kept is what surrounds it.** The kernel's disk encryption through LUKS2 and libcryptsetup; systemd-logind for sessions; systemd's user database interface (userdb), so the rest of the system learns about users from our service without `/etc/passwd`; PAM as the entry point for sign-in.
- **What we write.** The user record and where it is stored; the order of writes when a password changes (the new key is added and recorded before the old one is removed, so that at every instant at least one password opens the folder); key slots for the password, the recovery key and, later, a cloud-held key; opening and closing the folder; taking back a folder after a crash.
- **Ideas taken from homed:** a signed user record, and locking the folder when the machine sleeps.

## What it costs

- Security-critical code that we write, review and maintain. Its size is not known until it is built.
- We lose what homed would have given us later for free: its record format's ecosystem, FIDO2 and PKCS#11 unlock, and upstream's fixes.
- The work done on the homed wrapper is partly redone. The machine area, the stress test, the front end's interface and the tests are kept.

## What stays open

- How folders use the disk (Q121): the service makes it our choice.
- Whether the first implementation passes the stress test of [04-state-model.md](../specs/04-state-model.md) section 14.1. Until it does, the image keeps the homed wrapper.
  It did (every part, [spec 26](../specs/26-account-service.md) section 12), and the image has had it since 2026-12-15. The homed wrapper stayed in the source as a build option that no published image used, and was removed on 2026-12-28 (T1503).
- A report of homed's lockout to the systemd project, for the owner to file.

## Related

- Supersedes [D114](D114-homed-behind-our-front-end.md).
- [D112](D112-administration.md), [D128](D128-wipe-own-account.md), [D131](D131-last-administrator.md): what accounts may do, unchanged.
- Closes Q120; Q122 no longer applies.
