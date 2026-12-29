---
id: T2401
title: Certificates added to the computer: kept after a restart, and seen by every app
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T14:33Z
---

## Goal

A company or a school often has a certificate of its own, which a computer has to trust so that its internal sites open. This task finds out what happens with one on Rouge today, and settles where it is kept.

Two findings from T2355 on 2026-12-28:

- On the image, an added certificate is written to a folder that is made new at every start. So it is probably lost at a restart. That was read, not tried.
- Inside an app, some programs see an added certificate and others do not: those that check with GnuTLS or NSS do, `curl`, `openssl` and `wget` do not.

It matters first for organizations (specs/40-organizations.md). Nobody waits for it today.

## Done when

- [ ] It is checked on an image whether a certificate that was added is still there after a restart
- [ ] Where added certificates are kept is decided and written in the state model's spec, with who may add one
- [ ] What programs inside an app's sandbox see of it is written down, for each of the common ways to check a certificate
