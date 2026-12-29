---
id: T2401
title: Certificates added to the computer: kept after a restart, and seen by every app
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T16:24Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

A company or a school often has a certificate of its own, which a computer has to trust so that its internal sites open. This task finds out what happens with one on Rouge today, and settles where it is kept.

Two findings from T2355 on 2026-12-28:

- On the image, an added certificate is written to a folder that is made new at every start. So it is probably lost at a restart. That was read, not tried.
- Inside an app, some programs see an added certificate and others do not: those that check with GnuTLS or NSS do, `curl`, `openssl` and `wget` do not.

It matters first for organizations (specs/40-organizations.md). Nobody waits for it today.

## Choice

A company or a school often needs its own certificate on a computer, so that its internal sites open. Whoever holds the key of such a certificate can read the encrypted traffic of every account on that computer. Who may add one? In both cases every account is told, and the network page names it for as long as it is there. Nobody waits for this today.

1. An administrator, in Settings, with their password each time; later an organization too (recommended)
2. Only an organization, through its own rules

## Done when

- [x] It is checked on an image whether a certificate that was added is still there after a restart
- [ ] Where added certificates are kept is decided and written in the state model's spec, with who may add one
- [x] What programs inside an app's sandbox see of it is written down, for each of the common ways to check a certificate

## Log

- 2026-12-29T16:14Z started
- 2026-12-29T16:16Z Trial in a virtual machine on an existing arm64 test image, with a certificate authority made for it.
- 2026-12-29T16:24Z Tried: a certificate that was added is gone after a restart. Inside apps GnuTLS and NSS see it; curl, openssl, wget and Python do not.
  - A proposal (where it is kept, who may add one, how apps get it) is with the coordinator.
- 2026-12-29T16:24Z checked: It is checked on an image whether a certificate that was added is still there after a restart
- 2026-12-29T16:24Z checked: What programs inside an app's sandbox see of it is written down, for each of the common ways to check a certificate
- 2026-12-29T16:24Z The coordinator's part of the proposal is settled, if the owner agrees that certificates may be added by hand:
  - Added certificates are kept in the computer's own encrypted area and applied at each start, so they outlast a restart, an update and a return to an older image.
  - An app sees them too, by a small patch of ours to Flatpak, and only on a computer where one was added.
  - One that has run out stays in the list and says so; nothing is removed by itself.
- 2026-12-29T16:24Z asked: A company or a school often needs its own certificate on a computer, so that its internal sites open. Whoever holds the key of such a certificate can read the encrypted traffic of every account on that computer. Who may add one? In both cases every account is told, and the network page names it for as long as it is there. Nobody waits for this today. (1: An administrator, in Settings, with their password each time; later an organization too (recommended); 2: Only an organization, through its own rules)
