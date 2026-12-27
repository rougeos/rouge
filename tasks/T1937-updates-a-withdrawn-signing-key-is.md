---
id: T1937
title: Updates: a withdrawn signing key is refused by the firmware (D440)
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T07:19Z
parent: T246
---

## Goal

A release that must never start again is refused by a computer's firmware, and no computer is left without something that starts.

Decided as D440: a computer trusts two offline keys of the owner's; the key that signs releases is a certificate that one of them issued. This is the part that has to be built before the first real key signs anything.

The design, with what was shown in virtual machines, is in spec 21, sections 5 and 6.5.

## Done when

- [ ] Test keys in two levels: an offline certificate in db, releases signed by a certificate it issued, and an image that says its generation
- [ ] The updater copies the boot loader when its signer differs, reads it back, and hands the notice to the firmware only under the rule of spec 21 section 5; each missing condition leaves the list alone
- [ ] It refuses to stage a release whose signer the firmware's list refuses
- [ ] In a virtual machine with Secure Boot: after the notice an old image does not start, going back one version and the fall back after a failed update still work, and a power cut at each step leaves a computer that starts
- [ ] On a real computer, with a person beside it: the same, and whether its firmware asks for a code

## Log

- 2026-12-27T07:19Z started
- 2026-12-27T07:19Z Design accepted with changes; building on base/signers from the tenth joint branch.
