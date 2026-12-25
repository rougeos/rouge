---
id: T246
title: Secure Boot: which signers we trust, and old signed boot images
status: in-progress
owner: t246-signers
area: os
created: 2026-12-19
updated: 2026-12-25T10:05Z
---

## Goal

Say which signers a machine's Secure Boot list (db) may hold for our boot chain to mean anything, and what stops an older signed boot image from being started again.

Found by the outside review of T218:
- the boot stub accepts an add-on (extra kernel arguments) signed by any key in db, so a machine that keeps a third-party certificate authority there accepts add-ons we never signed;
- and any boot image we once signed stays startable, with whatever it lacked, until there is rollback protection.

Only TEST keys exist today, so nothing signed with a real key is affected yet: this must be settled before the first real key signs anything

## Done when

- [ ] A proposal to the owner: which keys are enrolled on a machine we set up, and what we say about a machine that keeps the vendor's list
- [ ] A proposal for rollback protection of signed boot images (what systemd-boot, the stub and the TPM offer in our version), with what it costs at each update
- [ ] The limits that remain are written in spec 21 and in the decision record of T218

## Log

- 2026-12-19T07:52Z assigned: coordinator
- 2026-12-19T09:39Z From the delivery proposal (T214): nothing checks an image's signature before an update is staged (the container policy accepts anything; spec 21 section 8's second check is not built).
  - With public packages and TEST keys this is today's known state; it belongs with the signers question before any real key
- 2026-12-25T09:57Z assigned: t246-signers
- 2026-12-25T09:57Z started
- 2026-12-25T09:57Z Design begun: reading the specs, decisions, sealing code and the sources in our pinned versions
- 2026-12-25T10:03Z Sources read: systemd and bootc at our versions, TPM reference code, UEFI and Microsoft documents on card drivers and certificates
- 2026-12-25T10:03Z Design page and three questions written, with trials proposed and not run. Requirement found: the updater must refresh the boot loader by its signer, not only by version number, before any revocation
- 2026-12-25T10:04Z Coordinator accepted the direction; trials A, C, D (virtual machines only, TEST keys) approved and begun
- 2026-12-25T10:05Z The design is read and accepted as the direction. It is not a decision yet.
  - A computer trusts our two offline keys. The key that signs releases is a certificate they issue, one for each generation of releases.
  - Old releases with a serious fault are withdrawn by one small entry in the firmware's own block list, for a whole generation. A computer applies it only when both versions it keeps, and its boot loader, are newer, so going back and falling back keep working.
  - First it is tried on virtual firmware, then the owner is asked whether the online key may be issued by the offline one (it changes D121).
  - No boot loader signed by a third party for the first release.
