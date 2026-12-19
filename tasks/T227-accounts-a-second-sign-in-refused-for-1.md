---
id: T227
title: Accounts: a second sign-in refused for 1 MiB not set aside (seen once on a 1 TB partition)
status: in-progress
owner: accounts agent
area: os
created: 2026-12-19
updated: 2026-12-19T00:28Z
---

## Goal

A fault in a brick that stands, seen once on 2026-12-18 while testing page sizes (T211), on the 4 KiB baseline, with main's image (e9240cf7) and main's test scripts, in a VM under QEMU with HVF on the Mac: test O29 (sign-in and sign-out stay quick on a 1 TB partition, T188). The first sign-in passed; the SECOND sign-in of the same account was refused by the account service with 'NoDiskSpace: 1 MiB of the folder of u29 (1037693 MiB) are not set aside on the partition; it is not opened'. The same test passed on the 16 KiB disk and passes in CI on x86_64. A user whose sign-in is refused cannot reach their files, so this is to be understood and fixed before more is built on accounts: it is probably in the step that sets space aside at sign-in after the sign-out shrink (the 64 MiB pieces and the climb, spec 31, D155), where 1 MiB short suggests a rounding or a race with the rebalance after sign-out. The evidence is kept: build/pages16k/accounts-4k/ (results.md, results.json, journal-O.log, serial-O.log) and accounts-4k.log.

## Done when

- [ ] The cause found from the evidence, or reproduced (the same disk recipe under QEMU on the Mac; aarch64, 4 KiB pages)
- [ ] Fixed, with a test that fails without the fix; the fix reviewed by an outside harness (a mistake here locks a user out or loses data)
- [ ] Said plainly whether a user could be locked out for good by it, or whether a retry signs in

## Log

- 2026-12-19T00:28Z started
